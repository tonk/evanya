use evanya_core::{
    Core,
    config::Paths,
    db::repo,
    models::{Signature, SignatureDefaults},
};

#[tokio::test]
async fn signature_ownership_defaults_sanitization_and_persistence() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::for_tests(temp.path());
    let core = Core::start(paths.clone()).await.unwrap();
    core.db.write(|conn| {
        conn.execute_batch("INSERT INTO accounts(id,email,provider,auth_kind,username,incoming_host,incoming_port,smtp_host,smtp_port,created_at,mail_protocol,settings_json) VALUES (1,'alice@example.org','generic','password','alice','imap.example.org',993,'smtp.example.org',465,0,'imap','{\"connection\":{\"incomingSecurity\":\"tls\",\"smtpSecurity\":\"tls\"}}'),(2,'bob@example.org','generic','password','bob','imap.example.org',993,'smtp.example.org',465,0,'imap','{\"connection\":{\"incomingSecurity\":\"tls\",\"smtpSecurity\":\"tls\"}}')")?;
        Ok(())
    }).await.unwrap();
    let saved = core
        .save_signature(Signature {
            id: String::new(),
            account_id: 1,
            name: " Work ".into(),
            html: "<b>Alice</b><script>alert(1)</script><img src='https://example.org/tracker'>"
                .into(),
            ..Signature::default()
        })
        .await
        .unwrap();
    assert_eq!(saved.name, "Work");
    assert!(!saved.html.contains("script"));
    assert!(!saved.html.contains("img"));
    assert!(saved.html.contains("<b>Alice</b>"));
    let defaults = SignatureDefaults {
        new_id: Some(saved.id.clone()),
        reply_id: Some(saved.id.clone()),
    };
    core.set_signature_defaults(1, defaults.clone())
        .await
        .unwrap();
    assert!(core.set_signature_defaults(2, defaults).await.is_err());
    assert!(
        core.save_signature(Signature {
            account_id: 2,
            ..saved.clone()
        })
        .await
        .is_err()
    );
    core.delete_signature(2, saved.id.clone()).await.unwrap();
    assert_eq!(core.get_settings().await.unwrap().signature_list.len(), 1);
    drop(core);
    let core = Core::start(paths).await.unwrap();
    let settings = core.get_settings().await.unwrap();
    assert_eq!(
        settings.signature_defaults["1"].new_id,
        Some(saved.id.clone())
    );
    assert_eq!(settings.signature_list[0].html, saved.html);
    core.delete_signature(1, saved.id).await.unwrap();
    let settings = core.get_settings().await.unwrap();
    assert!(settings.signature_list.is_empty());
    assert!(settings.signature_defaults["1"].new_id.is_none());
    assert!(settings.signature_defaults["1"].reply_id.is_none());
    let old = core
        .db
        .read(|conn| repo::accounts::get_config(conn, 1))
        .await
        .unwrap()
        .unwrap();
    assert!(!old.settings.security.enabled());
}

#[tokio::test]
async fn protected_drafts_stay_local_and_queued_policy_cannot_downgrade() {
    use evanya_core::{
        mail_security::{MailSecurity, protect_draft},
        models::{Address, SaveDraftArgs},
    };
    let temp = tempfile::tempdir().unwrap();
    let core = Core::start(Paths::for_tests(temp.path())).await.unwrap();
    let policy = MailSecurity {
        require_encryption: true,
        signing_fingerprint: "INVALID-IMPORTED-FINGERPRINT".into(),
        ..Default::default()
    };
    let stored = policy.clone();
    core.db.write(move |conn| {
        conn.execute_batch("INSERT INTO accounts(id,email,provider,auth_kind,username,incoming_host,incoming_port,smtp_host,smtp_port,created_at,mail_protocol,settings_json) VALUES(1,'alice@example.org','gmail','oauth2','alice','imap.example.org',993,'smtp.example.org',465,0,'gmail','{\"connection\":{\"incomingSecurity\":\"tls\",\"smtpSecurity\":\"tls\"}}')")?;
        let mut config = repo::accounts::get_config(conn, 1)?.unwrap(); config.settings.security = stored;
        repo::accounts::set_settings(conn, 1, &config.settings)
    }).await.unwrap();
    let draft = core
        .save_draft(SaveDraftArgs {
            draft_id: None,
            account_id: 1,
            from: None,
            to: vec![Address {
                name: None,
                email: "bob@example.org".into(),
            }],
            cc: vec![],
            bcc: vec![],
            subject: "Private".into(),
            body_text: "Local only".into(),
            body_html: None,
            mode: "new".into(),
            in_reply_to_message_id: None,
            attachments: vec![],
            importance: 0,
        })
        .await
        .unwrap();
    let pending: i64 = core.db.read(move |conn| Ok(conn.query_row("SELECT COUNT(*) FROM pending_actions WHERE message_id=?1 AND kind='save_draft' AND state='pending'", [draft], |r| r.get(0))?)).await.unwrap();
    assert_eq!(pending, 0);
    // Pin protected intent then turn the account default off. Dispatch must
    // still reject the invalid imported fingerprint before invoking GnuPG,
    // instead of returning plaintext or touching the user's keyring.
    core.db
        .write(move |conn| {
            repo::actions::enqueue(
                conn,
                1,
                "send",
                Some(draft),
                None,
                &serde_json::json!({"draftId":draft,"mailSecurity":policy}),
                None,
            )?;
            let mut config = repo::accounts::get_config(conn, 1)?.unwrap();
            config.settings.security = Default::default();
            repo::accounts::set_settings(conn, 1, &config.settings)
        })
        .await
        .unwrap();
    let result = protect_draft(
        &core.db,
        1,
        draft,
        b"From: alice@example.org\r\nContent-Type: text/plain\r\n\r\nPrivate".to_vec(),
        vec![],
    )
    .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn replacing_account_signatures_keeps_ids_and_cleans_input() {
    let temp = tempfile::tempdir().unwrap();
    let core = Core::start(Paths::for_tests(temp.path())).await.unwrap();
    core.db.write(|conn| {
        conn.execute_batch("INSERT INTO accounts(id,email,provider,auth_kind,username,incoming_host,incoming_port,smtp_host,smtp_port,created_at,mail_protocol,settings_json) VALUES (1,'alice@example.org','generic','password','alice','imap.example.org',993,'smtp.example.org',465,0,'imap','{\"connection\":{\"incomingSecurity\":\"tls\",\"smtpSecurity\":\"tls\"}}'),(2,'bob@example.org','generic','password','bob','imap.example.org',993,'smtp.example.org',465,0,'imap','{\"connection\":{\"incomingSecurity\":\"tls\",\"smtpSecurity\":\"tls\"}}')")?;
        Ok(())
    }).await.unwrap();
    let bob = core
        .save_signature(Signature {
            id: "sig-shared".into(),
            account_id: 2,
            name: "Bob".into(),
            html: "Bob".into(),
            ..Signature::default()
        })
        .await
        .unwrap();
    core.save_signature(Signature {
        id: "sig-old".into(),
        account_id: 1,
        name: "Old".into(),
        html: "Old".into(),
        ..Signature::default()
    })
    .await
    .unwrap();

    let signature = |id: &str, name: &str| Signature {
        id: id.into(),
        account_id: 99,
        name: name.into(),
        html: "<b>Alice</b><script>alert(1)</script>".into(),
        ..Signature::default()
    };
    core.replace_account_signatures(
        1,
        vec![
            signature("sig-work", " Work "),
            signature(&bob.id, "Clash"),
            signature("bad id!", "Odd"),
        ],
        SignatureDefaults {
            new_id: Some("sig-work".into()),
            reply_id: Some(bob.id.clone()),
        },
    )
    .await
    .unwrap();

    let settings = core.get_settings().await.unwrap();
    let alice = settings
        .signature_list
        .iter()
        .filter(|s| s.account_id == 1)
        .collect::<Vec<_>>();
    assert_eq!(alice.len(), 3);
    assert!(alice.iter().all(|s| !s.html.contains("script")));
    assert_eq!(alice[0].id, "sig-work");
    assert_eq!(alice[0].name, "Work");
    // Bob's signature keeps its id; Alice's copy gets a new one.
    assert_ne!(alice[1].id, bob.id);
    assert!(alice[2].id.starts_with("sig-") && alice[2].id != "bad id!");
    assert!(
        settings
            .signature_list
            .iter()
            .any(|s| s.id == bob.id && s.account_id == 2)
    );
    assert!(!settings.signature_list.iter().any(|s| s.id == "sig-old"));
    let defaults = &settings.signature_defaults["1"];
    assert_eq!(defaults.new_id.as_deref(), Some("sig-work"));
    assert_eq!(defaults.reply_id.as_deref(), Some(alice[1].id.as_str()));

    core.replace_account_signatures(1, Vec::new(), SignatureDefaults::default())
        .await
        .unwrap();
    let settings = core.get_settings().await.unwrap();
    assert!(!settings.signature_list.iter().any(|s| s.account_id == 1));
    assert!(!settings.signature_defaults.contains_key("1"));
    assert!(
        core.replace_account_signatures(3, Vec::new(), SignatureDefaults::default())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn unsubscribed_mailboxes_travel_by_name_and_wait_for_their_folder() {
    let temp = tempfile::tempdir().unwrap();
    let core = Core::start(Paths::for_tests(temp.path())).await.unwrap();
    let (work, news) = core.db.write(|conn| {
        conn.execute_batch("INSERT INTO accounts(id,email,provider,auth_kind,username,incoming_host,incoming_port,smtp_host,smtp_port,created_at,mail_protocol,settings_json) VALUES (1,'alice@example.org','generic','password','alice','imap.example.org',993,'smtp.example.org',465,0,'imap','{\"connection\":{\"incomingSecurity\":\"tls\",\"smtpSecurity\":\"tls\"}}')")?;
        let work = repo::folders::upsert(conn, 1, "Work", Some("/"), None)?;
        conn.execute(
            "INSERT INTO labels (name, color, keyword, position, scope, owner_account_id, origin)
             VALUES ('News', '#666666', 'news', 0, 'account', 1, 'provider')",
            [],
        )?;
        Ok((work, conn.last_insert_rowid()))
    }).await.unwrap();

    let settings = core
        .replace_unsubscribed_mailboxes(
            1,
            vec!["Work".into(), "Later/Archive".into()],
            vec!["News".into()],
        )
        .await
        .unwrap();
    assert_eq!(settings.unsubscribed_folders, vec![work]);
    assert_eq!(settings.unsubscribed_labels, vec![news]);
    assert_eq!(settings.pending_unsubscribed.len(), 1);
    assert_eq!(settings.pending_unsubscribed[0].name, "Later/Archive");

    let mut names = core.unsubscribed_mailbox_names().await.unwrap();
    names.sort_by(|a, b| (&a.kind, &a.name).cmp(&(&b.kind, &b.name)));
    let names = names
        .iter()
        .map(|name| (name.kind.as_str(), name.name.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        [
            ("folder", "Later/Archive"),
            ("folder", "Work"),
            ("label", "News")
        ]
    );

    // Nothing has appeared yet.
    assert!(core.resolve_pending_unsubscribed().await.unwrap().is_none());
    let later = core
        .db
        .write(|conn| repo::folders::upsert(conn, 1, "Later/Archive", Some("/"), None))
        .await
        .unwrap();
    let settings = core.resolve_pending_unsubscribed().await.unwrap().unwrap();
    assert_eq!(settings.unsubscribed_folders, vec![work, later]);
    assert!(settings.pending_unsubscribed.is_empty());

    // Replacing starts the account over.
    let settings = core
        .replace_unsubscribed_mailboxes(1, Vec::new(), Vec::new())
        .await
        .unwrap();
    assert!(settings.unsubscribed_folders.is_empty());
    assert!(settings.unsubscribed_labels.is_empty());
}
