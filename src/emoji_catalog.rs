//! The emoji the composer's picker offers, with the words to find them by.
//!
//! Each emoji is found by its English and Dutch CLDR short names, the
//! older Unicode character name where it differs (such as "heavy black
//! heart") and the Dutch CLDR keywords (such as "duim" for 👍). The names
//! and keywords come from Unicode CLDR 49, under the Unicode License v3.
//! The groups follow the picker's tabs in `ui/components/emoji-picker.slint`,
//! in the same order.

/// One emoji: the text it inserts, its names and further search words.
pub(crate) struct Emoji {
    pub(crate) glyph: &'static str,
    /// Unicode's English CLDR short name.
    pub(crate) name: &'static str,
    /// The Dutch CLDR short name.
    pub(crate) name_nl: &'static str,
    /// The older Unicode character name where it differs, and the Dutch
    /// CLDR keywords.
    pub(crate) keywords: &'static str,
}

const fn e(
    glyph: &'static str,
    name: &'static str,
    name_nl: &'static str,
    keywords: &'static str,
) -> Emoji {
    Emoji {
        glyph,
        name,
        name_nl,
        keywords,
    }
}

/// The picker's tabs, in order.
#[rustfmt::skip]
pub(crate) const GROUPS: [&[Emoji]; 7] = [
    // Smileys
    &[
        e("😀", "grinning face", "grijnzend gezicht", "blij fijn glimlachen grijns lach lachen leuk tanden vrolijk"),
        e("😃", "grinning face with big eyes", "grijnzend gezicht met grote ogen", "smiling face with open mouth blij gaaf glimlachen grijns groot joepie lach mond open tanden"),
        e("😄", "grinning face with smiling eyes", "grijnzend gezicht met lachende ogen", "smiling face with open mouth and smiling eyes blij glimlachen grijns lach lachen lol mond oog open"),
        e("😁", "beaming face with smiling eyes", "stralend gezicht met lachende ogen", "grinning face with smiling eyes blij fijn glimlachen grijns grijnzend lach oog tanden"),
        e("😆", "grinning squinting face", "grijnzend gezicht met dichtgeknepen ogen", "smiling face with open mouth and tightly-closed eyes blij gesloten glimlachen haha hahaha lach lachen lol mond open rofl scheelzien"),
        e("😅", "grinning face with sweat", "grijnzend gezicht met zweetdruppels", "smiling face with open mouth and cold sweat gestrest glimlachen koud lach mond neerslachtig nerveus open opgewonden stress zweet"),
        e("🤣", "rolling on the floor laughing", "gezicht dat op de grond rolt van het lachen", "blij grappig haha hehe hilarisch huilen lmao lol rofl roflmao rollen traan vloer vreugde"),
        e("😂", "face with tears of joy", "gezicht met tranen van vreugde", "blij gevoelens grappig haha hehe hilarisch huilen lachen lmao lol rofl roflmao traan"),
        e("🙂", "slightly smiling face", "enigszins lachend gezicht", "blij glimlachen lach"),
        e("🙃", "upside-down face", "omgekeerd gezicht", "glimlach hehe"),
        e("😉", "winking face", "knipogend gezicht", "flirten hartenbreker knipogen knipoog knipoogt plagerij sexy zwoel"),
        e("😊", "smiling face with smiling eyes", "lachend gezicht met lachende ogen", "blozen gelukkig glimlach glimlachen oog tevreden"),
        e("😇", "smiling face with halo", "lachend gezicht met halo", "blij elfje engel engelachtig engelen fantasie geest gezegend glimlach glimlachen onschuldig sprookje stralenkrans verhaal vredig"),
        e("🥰", "smiling face with hearts", "lachend gezicht met hartjes", "smiling face with smiling eyes and three hearts 3 crush dol glimlach glimlachen hart hou van jou jou liefde romantiek"),
        e("😍", "smiling face with heart-eyes", "lachend gezicht met hartvormige ogen", "smiling face with heart-shaped eyes gevoelens hartjes hartjesogen kussen lach liefde oog romantiek schatje"),
        e("🤩", "star-struck", "sterren in de ogen", "grinning face with star eyes gezicht grijnzend lach opgewonden ster sterren als ogen wauw"),
        e("😘", "face blowing a kiss", "gezicht dat kus toeblaast", "face throwing a kiss flirten hartje kusje blazen kussen romantiek smiley xoxo zoen"),
        e("😗", "kissing face", "kussend gezicht", "afspraakje date hou van jou hvj kus kussen smiley xoxo zoen"),
        e("😚", "kissing face with closed eyes", "kussend gezicht met gesloten ogen", "blosjes blozen kus kussend gezicht met ogen dicht oog rode wangen smiley zoen"),
        e("😙", "kissing face with smiling eyes", "kussend gezicht met lachende ogen", "143 afspraakje daten flirten gesloten ik hou van je kus kussen lach lachen liefde nacht oog"),
        e("😋", "face savoring food", "lachend gezicht dat lippen likt", "face savouring delicious food genieten glimlach jammie lekker mmm smiley smullen"),
        e("😛", "face with tongue", "gezicht met uitgestoken tong", "face with stuck-out tongue gezicht met uitgestoken tong en open ogen grapje grappig ontdeugend smiley tong uitsteken uitgesteken tong"),
        e("😜", "winking face with tongue", "knipoog met uitgestoken tong", "face with stuck-out tongue and winking eye gezicht gezicht met uitgestoken tong en knipoog grap grapjas oog plagen smiley"),
        e("🤪", "zany face", "gek gezicht", "grinning face with one large and one small eye gekke blik gestoord groot klein oog smiley"),
        e("😝", "squinting face with tongue", "gezicht met uitgestoken tong en dichtgeknepen ogen", "face with stuck-out tongue and tightly-closed eyes bah dichte ogen oog smaak smerig smiley vies vreselijk"),
        e("🤑", "money-mouth face", "gezicht met geld in de mond", "betaald geldmond"),
        e("🤗", "smiling face with open hands", "blij gezicht met uitgestoken handen", "hugging face knuffel knuffelen"),
        e("🤭", "face with hand over mouth", "gezicht met hand over de mond", "smiling face with smiling eyes and hand covering mouth geheim geschrokken giechelen oeps smiley verrast"),
        e("🤫", "shushing face", "gezicht dat tot stilte maant", "face with finger covering closed lips manen sst stil"),
        e("🤔", "thinking face", "nadenkend gezicht", "afvragen denken hmm kin nadenken overwegen"),
        e("🤐", "zipper-mouth face", "gezicht met een rits als mond", "dicht geheim houden stil zwijg"),
        e("🤨", "face with raised eyebrow", "gezicht met opgeheven wenkbrauw", "face with one eyebrow raised afkeurend frons gezicht met opgetrokken wenkbrauw hmm ongeloof sceptisch skeptisch smiley verrassing wantrouwen wantrouwend wat"),
        e("😐", "neutral face", "neutraal gezicht", "geen commentaar jaloers niet leuk ongemakkelijk pokerface pokergezicht uitdrukkingsloos uitgestreken"),
        e("😑", "expressionless face", "uitdrukkingsloos gezicht", "dichtgeknepen geen commentaar geen uitdrukking jaloers lame omg ontevreden smiley tegenzin ugh vooruit wtf"),
        e("😶", "face without mouth", "gezicht zonder mond", "geen mond geheim niets zeggen persoon rustig smiley sprakeloos stil zwijgen"),
        e("😏", "smirking face", "gniffelend gezicht", "arrogant flirten gezicht met grote grijns gladjes gniffelen grijnzen schuin smiley swag vol van zichzelf wenkbrauwen"),
        e("😒", "unamused face", "chagrijnig gezicht", "boos ehm jaloers niet blij niet leuk ongelukkig smiley ugh uhh verveeld whatever"),
        e("🙄", "face with rolling eyes", "gezicht met rollende ogen", "rollen rollen met de ogen schaduw ugh wat dan ook"),
        e("😬", "grimacing face", "gezicht met grimas", "grimasgezicht grinniken niks oeps ongemakkelijk smiley tanden op elkaar"),
        e("😌", "relieved face", "opgelucht gezicht", "kalmte opluchting vrede zen"),
        e("😔", "pensive face", "peinzend gezicht", "afgewezen balen moedeloos smiley teleurgesteld terneergeslagen triest verdrietig verloren"),
        e("😪", "sleepy face", "slaperig gezicht", "huilen slaap smiley traan"),
        e("🤤", "drooling face", "kwijlend gezicht", ""),
        e("😴", "sleeping face", "slapend gezicht", "bedtijd dutje gapen moe slaap slaap lekker slapen smiley vermoeid welterusten zzz"),
        e("😷", "face with medical mask", "gezicht met doktersmasker", "besmet dokter gezicht met masker koud masker medicijn medisch masker smiley virus ziek"),
        e("🤒", "face with thermometer", "gezicht met thermometer", "niet lekker ziek"),
        e("🤕", "face with head-bandage", "gezicht met een verband om het hoofd", "gewond gezicht met hoofdverband pijn verwonding"),
        e("🤢", "nauseated face", "misselijk gezicht", "gadver overgeven vies ziek"),
        e("🤮", "face vomiting", "brakend gezicht", "face with open mouth vomiting braaksel braken misselijk overgeven spuwen walgelijk ziek"),
        e("🤧", "sneezing face", "niezend gezicht", "gezondheid griep koorts niezen ziek"),
        e("🥵", "hot face", "heet gezicht", "overheated face beroerte hijgen hitte koortsig rood gezicht sterven tong zweten"),
        e("🥶", "cold face", "koud gezicht", "freezing face bevriezen bevriezing blauw ijspegels onder nul tanden"),
        e("🥴", "woozy face", "wazig gezicht", "face with uneven eyes and wavy mouth aangeschoten beneveld beschonken dronken duizelig mond ogen scheel"),
        e("😵", "face with crossed-out eyes", "duizelig gezicht", "dizzy face dood gezicht met mond open en kruisjes als ogen smiley ziek"),
        e("🤯", "exploding head", "ontploffend hoofd", "shocked face with exploding head exploderen geschokt ondersteboven onmogelijk smiley verbaasd verbijsterd verrast wow"),
        e("🤠", "cowboy hat face", "gezicht met cowboyhoed", "face with cowboy hat cowboy cowgirl hoed"),
        e("🥳", "partying face", "feestend gezicht", "face with party horn and party hat feest feesten fuif gelukkig hoed hoera opgewonden roltong verjaardag vieren viering"),
        e("😎", "smiling face with sunglasses", "lachend gezicht met zonnebril", "bril chillen cool gaaf geweldig glimlach ontspannen stijl stoer strand"),
        e("🤓", "nerd face", "nerdgezicht", "geek gezicht gezicht met bril en tanden nerd nerderig smiley"),
        e("🧐", "face with monocle", "gezicht met monocle", "chic klasse rijk saai"),
        e("😕", "confused face", "verward gezicht", "hmm ik weet het niet in de war ontevreden peinzend smiley teleurgesteld uhm"),
        e("😟", "worried face", "bezorgd gezicht", "bedroefd gestresst nerveus smiley stress triest zenuwen zorgen"),
        e("🙁", "slightly frowning face", "licht fronsend gezicht", "fronsen verdrietig"),
        e("😮", "face with open mouth", "gezicht met open mond", "geschokt geschrokken oeps omg ongelofelijk ongelooflijk sympathie vergeten wauw"),
        e("😯", "hushed face", "verstomd gezicht", "geschokt omg smiley verbaasd verrast wauw wow"),
        e("😲", "astonished face", "verbaasd gezicht", "geschokt kosten nee omg totaal"),
        e("😳", "flushed face", "blozend gezicht", "beschaamd gek heet hitte jeetje onder de indruk ongeloof ongemakkelijk sjonge verbaasd verbijsterd wat wauw"),
        e("🥺", "pleading face", "smekend gezicht", "face with pleading eyes alsjeblieft genade grote ogen smeken smekende blik smiley verdrietig waarom niet zielig gezicht"),
        e("😦", "frowning face with open mouth", "fronsend gezicht met open mond", "bang betrapt eng frons fronsen hoede verrassing wat wauw"),
        e("😧", "anguished face", "gekweld gezicht", "bang lijden lijdend ontevreden smiley stress verrast"),
        e("😨", "fearful face", "bang gezicht", "angst angstig bezorgd schuld"),
        e("😰", "anxious face with sweat", "angstig gezicht met zweetdruppel", "face with open mouth and cold sweat angstzweet blauw blauw gezicht met angstzweet gehaast gezicht met open mond en zweetdruppel koud nerveus zweet"),
        e("😥", "sad but relieved face", "teleurgesteld maar opgelucht gezicht", "disappointed but relieved face bijna ingewikkeld oef smiley zweetdruppel zweten"),
        e("😢", "crying face", "huilend gezicht", "bedroefd gevoelens huilen smiley traan triest"),
        e("😭", "loudly crying face", "hard huilend gezicht", "bedroefd hard huilen huilen ontroostbaar smiley snikken traan tranen tranen met tuiten"),
        e("😱", "face screaming in fear", "angstig schreeuwend gezicht", "angst bang doodsbang geschrokken gezicht dat schreeuwt van angst munch schreeuw schreeuwend van angst smiley"),
        e("😖", "confounded face", "onthutst gezicht", "bah boos gefrustreerd geïrriteerd smiley verdrietig verwarring"),
        e("😣", "persevering face", "volhardend gezicht", "concentratie concentreren focus hoofdpijn volharden volharding"),
        e("😞", "disappointed face", "teleurgesteld gezicht", "afgewezen afwijzing bedroefd niet blij schuldig smiley teleurstelling terneergeslagen triest verloren"),
        e("😓", "downcast face with sweat", "neerslachtig gezicht met zweetdruppel", "face with cold sweat angstzweet bang dichtgeknepen ogen gezicht met angstzweet koud nerveus smiley zweet"),
        e("😩", "weary face", "moe gezicht", "aanstellen honger nee ontevreden smiley tegenzin vermoeid zeuren"),
        e("😫", "tired face", "vermoeid gezicht", "bah jakkes moe niesen niezen smiley vies"),
        e("🥱", "yawning face", "gapend gezicht", "bed dutje gaap gapen geeuwen moe rusten saai slaap lekker slaperig vermoeid verveeld"),
        e("😤", "face with steam from nose", "gezicht blazend van woede", "face with look of triumph boos gewonnen gezicht met stoom uit neus kokend van woede ontevreden triomf witheet woedend ziedend"),
        e("😡", "enraged face", "pruilend gezicht", "pouting face boos kwaad rood smiley woede woedend"),
        e("😠", "angry face", "boos gezicht", "fronsen gefrustreerd kwaad smiley woedend"),
        e("🤬", "face with symbols on mouth", "gezicht met symbolen op mond", "serious face with symbols covering mouth boos censuur gezicht met tekens over mond kwaad schelden smiley vloeken"),
        e("😈", "smiling face with horns", "lachend gezicht met hoorns", "duivels fantasie glimlach lach lachend paars gezicht met hoorns ondeugend smiley sprookje"),
        e("👿", "angry face with horns", "boos gezicht met hoorns", "imp boos duiveltje demon duivel duivels fantasie kleine duivel paars duivelsgezicht smiley sprookje"),
        e("💀", "skull", "schedel", "dood doodshoofd gezicht monster skelet sprookje"),
        e("💩", "pile of poo", "drol", "grappig monster poep poep met gezichtje smiley stinkt"),
        e("🤡", "clown face", "clownsgezicht", "clown gezicht"),
        e("👻", "ghost", "spook", "boe fantasie geest gezicht halloween monster spook met tong uit mond sprookje uitgestoken tong wezen"),
        e("👽", "alien", "buitenaards wezen", "extraterrestrial alien alien fantasie gezicht monster ruimte sprookje ufo"),
        e("🤖", "robot", "robot", "robot face gezicht monster"),
        e("😺", "grinning cat", "grijnzende kat", "smiling cat face with open mouth dier gezicht grijnzen lach lachen mond open"),
    ],
    // People and gestures
    &[
        e("👋", "waving hand", "zwaaiende hand", "waving hand sign ben je er doei groet groeten hallo is daar iemand moet gaan spreek je later tot later tot ziens ttyl zwaai zwaaien"),
        e("🤚", "raised back of hand", "achterkant van opgeheven hand", "achterzijde opgestoken hand hand omhoog handrug opgestoken rug van hand vijf vingers"),
        e("✋", "raised hand", "opgeheven hand", "5 hoog stop vijf"),
        e("🖖", "vulcan salute", "vulcaanse groet", "raised hand with part between middle and ring fingers hand leef lang en voorspoedig spock star trek vinger vulcan vulcangroet"),
        e("👌", "ok hand", "ok-handgebaar", "ok hand sign fantastisch geweldig goed hand oké prima top vingers"),
        e("🤏", "pinching hand", "hand met samengeknepen vingers", "beetje gebaar voor kleine hoeveelheid klein kleine hoeveelheid weinig"),
        e("✌️", "victory hand", "winnende hand", "peace twee vingers v vredesteken"),
        e("🤞", "crossed fingers", "gekruiste vingers", "hand with index and middle fingers crossed gekruist geluk hand kruisen vinger"),
        e("🤟", "love-you gesture", "ik-hou-van-je-gebaar", "i love you hand sign gebarentaal hand hvj ik hou van jou-gebaar ily"),
        e("🤘", "sign of the horns", "duivelshorens", "hand hoorns rock on teken vinger"),
        e("🤙", "call me hand", "bel me-gebaar", "bel mij-gebaar bellen hand handgebaar voor bellen"),
        e("👈", "backhand index pointing left", "achterkant van hand met naar links wijzende wijsvinger", "white left pointing backhand index vinger wijs wijzen"),
        e("👉", "backhand index pointing right", "achterkant van hand met naar rechts wijzende wijsvinger", "white right pointing backhand index vinger wijs wijzen"),
        e("👆", "backhand index pointing up", "achterkant van hand met omhoog wijzende wijsvinger", "white up pointing backhand index vinger wijs wijzen"),
        e("👇", "backhand index pointing down", "achterkant van hand met omlaag wijzende wijsvinger", "white down pointing backhand index vinger wijs wijzen"),
        e("☝️", "index pointing up", "omhoog wijzende wijsvinger", "white up pointing index dit hand vinger wijs wijzen"),
        e("👍", "thumbs up", "duim omhoog", "thumbs up sign +1 goed hand ja leuk"),
        e("👎", "thumbs down", "duim omlaag", "thumbs down sign -1 fout hand lichaam niet goed niet leuk slecht stom"),
        e("✊", "raised fist", "opgeheven vuist", "gebald hand solidariteit stoot"),
        e("👊", "oncoming fist", "stotende vuist", "fisted hand sign boks gebald gebalde vuist groet hand mee eens stoot"),
        e("🤛", "left-facing fist", "naar links gerichte vuist", "linksom"),
        e("🤜", "right-facing fist", "naar rechts gerichte vuist", "rechtsom"),
        e("👏", "clapping hands", "klappende handen", "clapping hands sign applaudiseren applaus bidden dankjewel gefeliciteerd goed gedaan goedkeuring hand hoera klappen"),
        e("🙌", "raising hands", "juichend omhooggestoken handen", "person raising both hands in celebration feest gebaar hand hoera lof omhoog"),
        e("👐", "open hands", "open handen", "open hands sign hand jazz hands"),
        e("🤲", "palms up together", "beide handpalmen omhoog", "bidden gebed hand kommetje maken met handen palmen bij elkaar"),
        e("🤝", "handshake", "handdruk", "deal hand overeenkomst schudden vergadering"),
        e("🙏", "folded hands", "gevouwen handen", "person with folded hands alsjeblieft bedankt bidden buigen dank gebaar gebed geef me de vijf gezegend hand handen tegen elkaar high five smeken vragen"),
        e("✍️", "writing hand", "schrijvende hand", "schrijf schrijven"),
        e("💪", "flexed biceps", "spierballen", "aanspannen arm biceps bodybuilder flex gewichtheffen spannen spier spierbal sportschool sterk strip"),
        e("👀", "eyes", "ogen", "gezicht kijken omg ondeugend oog staren"),
        e("👁️", "eye", "oog", "één oog lichaam pupil"),
        e("👂", "ear", "oor", "geluid horen lichaam luisteren"),
        e("👃", "nose", "neus", "geur lichaam ruiken stinkt"),
        e("🧠", "brain", "brein", "hersenen intelligent slim"),
        e("👄", "mouth", "mond", "kus lippen open mond roze lippen zoen"),
        e("👶", "baby", "baby", "jong kindje pasgeboren persoon"),
        e("🧒", "child", "kind", "heldere ogen jong jonger kleinkind"),
        e("👦", "boy", "jongen", "jong kind persoon"),
        e("👧", "girl", "meisje", "dochter enthousiast jong maagd persoon staartjes sterrenbeeld"),
        e("🧑", "person", "volwassene", "adult persoon"),
        e("👨", "man", "man", "volwassen vriend"),
        e("👩", "woman", "vrouw", "dame volwassene"),
        e("🧓", "older person", "oudere persoon", "older adult bejaard genderneutraal niet nader omschreven geslacht oud ouder persoon oudere volwassene volwassene"),
        e("👴", "old man", "oude man", "older man grootvader kaal opa oud ouder volwassen wijs"),
        e("👵", "old woman", "oude vrouw", "older woman dame grootmoeder oma oud ouder volwassene wijs"),
        e("🙋", "person raising hand", "persoon met opgeheven hand", "happy person raising one hand antwoord blij gebaar ik weet het omhoog vraag vrouw die hand opsteekt"),
        e("🙇", "person bowing", "buigende persoon", "person bowing deeply buigende man buiging diepe buiging excuses gebaar persoon die buiging maakt sorry spijt verontschuldiging"),
        e("🤦", "person facepalming", "persoon die het gezicht met de hand bedekt", "face palm ergernis gebaar hand voor gezicht niet opnieuw ongeloof ongelooflijk palm schaamte zucht"),
        e("🤷", "person shrugging", "persoon die schouders ophaalt", "shrug gebaar idk ik weet het niet misschien onverschilligheid onwetend onwetendheid schouderophalen twijfel"),
        e("🙅", "person gesturing no", "persoon die nee-gebaar maakt", "face with no good gesture gebaar hand illegaal nee niet verboden"),
        e("🙆", "person gesturing ok", "persoon die ok-gebaar maakt", "face with ok gesture gebaar gebaren hand oefening ok omg"),
        e("💁", "person tipping hand", "persoon achter informatiebalie", "information desk person brutaal hand hand ophouden hulp informatie knikken roddelen sarcasme sarcastisch uitleg geven vrouw met hand omhoog"),
        e("🧔", "person: beard", "persoon: baard", "bearded person bebaard persoon persoon met baard"),
        e("👮", "police officer", "politieagent", "agent arresteren beroep boete misdaad persoon politie politieman werk"),
        e("🕵️", "detective", "detective", "sleuth or spy speurder spion"),
        e("👷", "construction worker", "bouwvakker", "bouw helm klusser man persoon renovatie renoveren werk"),
        e("🤴", "prince", "prins", "fantasie koning koninklijk kroon royalty sprookje"),
        e("👸", "princess", "prinses", "fantasie koningin kroon persoon sprookje vrouw met kroon"),
        e("🎅", "santa claus", "kerstman", "father christmas fantasie feestdag kerst kerstmis viering vrolijk"),
        e("🧙", "mage", "magiër", "fantasie heks magie spreuk sprookje tovenaar tovenares"),
        e("🦸", "superhero", "superheld", "goed held superkracht"),
        e("🏃", "person running", "hardloper", "runner hardlopen hollen joggen man marathon persoon rennen snel sport"),
        e("🚶", "person walking", "voetganger", "pedestrian lopen persoon slenteren stappen struien wandelaar wandelen"),
        e("💃", "woman dancing", "dansende vrouw", "dancer dansen dansende vrouw met rode jurk danseres elegant feest flamenco persoon salsa tango"),
        e("🕺", "man dancing", "dansende man", "dansen disco feest festival flamenco persoon salsa tango"),
        e("👪", "family", "gezin", "kind"),
        e("💑", "couple with heart", "stel met hart", "jubileum liefde personen relatie romantiek stelletje stelletje met hart verliefd"),
        e("💏", "kiss", "kus", "afspraakje date kussen liefde personen romantiek stel stelletje verliefd"),
        e("🗣️", "speaking head", "silhouet van sprekend hoofd", "speaking head in silhouette gezicht spreek spreken"),
        e("👤", "bust in silhouette", "silhouet van persoon", "buste mysterieus schaduw"),
        e("👥", "busts in silhouette", "silhouet van twee personen", "bff buste bustes in silhouet schaduw vrienden"),
    ],
    // Hearts and symbols
    &[
        e("❤️", "red heart", "rood hart", "heavy black heart emotie liefde"),
        e("🧡", "orange heart", "oranje hart", ""),
        e("💛", "yellow heart", "geel hart", "emotie hou van jou hvj liefde"),
        e("💚", "green heart", "groen hart", "hou van jou hvj romantisch xoxo"),
        e("💙", "blue heart", "blauw hart", "emotie hou van jou hvj liefde romantiek"),
        e("💜", "purple heart", "paars hart", "emotie hou van jou hvj"),
        e("🖤", "black heart", "zwart hart", "kwaad slecht verdorven"),
        e("🤍", "white heart", "wit hart", "liefde symbool"),
        e("🤎", "brown heart", "bruin hart", "liefde symbool"),
        e("💔", "broken heart", "gebroken hart", "alleen breken droevig eenzaam emotie liefdesverdriet verdrietig"),
        e("❣️", "heart exclamation", "hart als uitroepteken", "heavy heart exclamation mark ornament hart met druppel eronder interpunctie leesteken punctuatie teken uitroep uitroepteken met hart"),
        e("💕", "two hearts", "twee harten", "hart hou van jou hvj jubileum liefde xoxo"),
        e("💞", "revolving hearts", "ronddraaiende harten", "draaien draaiende harten emotie hart jubileum"),
        e("💓", "beating heart", "kloppend hart", "cardio hartslag hou van jou hvj kloppen slaan"),
        e("💗", "growing heart", "groeiend hart", "emotie hartslag hou van jou hvj kloppend hart nerveus spannend xoxo"),
        e("💖", "sparkling heart", "fonkelend hart", "glinsterend hou van jou hvj spannend sprankelend xoxo"),
        e("💘", "heart with arrow", "hart met pijl", "afspraakje cupido date hou van jou hvj liefde pijl door hart romantiek valentijn"),
        e("💝", "heart with ribbon", "hart met strik", "emotie hou van jou hvj liefde valentijn xoxo"),
        e("💯", "hundred points", "maximumscore", "hundred points symbol 100 100 punten beste cijfer fantastisch foutloos getal geweldig score top zeker"),
        e("💢", "anger symbol", "woedesymbool", "boos cartoonesk kwaad ontdaan strip symbool teken woede"),
        e("💥", "collision", "botsing", "collision symbol boem bom botsen ontploffen strip"),
        e("💫", "dizzy", "duizelig", "dizzy symbol cartoonesk ster strip vallende ster"),
        e("💦", "sweat droplets", "zweetdruppels", "splashing sweat symbol druppels spetteren sporten strip water work-out zweet"),
        e("💨", "dashing away", "wegrennen", "dash symbol cartoonesk moet gaan rennen rook scheet strip vertrokken weg wind"),
        e("💬", "speech balloon", "spraakballon", "aan het typen ballon cartoonesk dialoog spraak strip tekstballon tekstballon met puntjes"),
        e("💭", "thought balloon", "gedachteballon", "ballon besef cartoonesk dagdromen denkballon denkwolkje gedachten gedachtenballon strip uitvinden uitvinding"),
        e("💤", "zzz", "slaapsymbool", "sleeping symbol cartoonesk goedenacht moe rust saai slaap slaapwel slapen slaperig strip vermoeid zzz"),
        e("✅", "check mark button", "knop voor vinkje", "white heavy check mark ✓ afgevinkt check gedaan klaar markeren vink voltooid"),
        e("☑️", "check box with check", "vinkje in vak", "ballot box with check ✓ check klaar stem uit vink"),
        e("✔️", "check mark", "vinkje", "heavy check mark ✓ afgevinkt check dikgedrukt klaar teken"),
        e("❌", "cross mark", "kruisteken", "× annuleren kruis teken vermenigvuldigen vermenigvuldiging x"),
        e("❎", "cross mark button", "knop voor kruis", "negative squared cross mark × teken vermenigvuldigen vermenigvuldiging vierkant x"),
        e("➕", "plus", "plus", "heavy plus sign +"),
        e("➖", "minus", "min", "heavy minus sign - − dikgedrukt teken wiskunde"),
        e("➗", "divide", "delen", "heavy division sign ÷ deling dikgedrukt teken wiskunde"),
        e("✖️", "multiply", "vermenigvuldigen", "heavy multiplication x × annuleren teken x"),
        e("❓", "red question mark", "rood vraagteken", "black question mark ornament ? interpunctie teken vraag"),
        e("❔", "white question mark", "wit vraagteken", "white question mark ornament ? contour interpunctie teken vraag"),
        e("❗", "red exclamation mark", "rood uitroepteken", "heavy exclamation mark symbol ! interpunctie teken uitroep"),
        e("❕", "white exclamation mark", "wit uitroepteken", "white exclamation mark ornament ! contour interpunctie teken uitroep"),
        e("‼️", "double exclamation mark", "dubbel uitroepteken", "! !! interpunctie teken uitroep"),
        e("⁉️", "exclamation question mark", "uitroepteken en vraagteken", "! !? ? interpunctie teken uitroep vraag vraagteken-uitroepteken"),
        e("⚠️", "warning", "waarschuwing", "warning sign voorzichtig"),
        e("🚫", "prohibited", "verboden", "no entry sign nee niet roken toegang"),
        e("⛔", "no entry", "geen toegang", "belemmerd doorgang ingang mislukt niet verboden verkeer"),
        e("🔞", "no one under eighteen", "niemand onder de 18", "no one under eighteen symbol achttien beperking één leeftijd minderjarig nee niet verboden"),
        e("♻️", "recycling symbol", "recycling-symbool", "black universal recycling symbol recycle recycling symbool"),
        e("🔔", "bell", "bel", "kerkklok klok luiden pauze rinkelen"),
        e("🔕", "bell with slash", "doorgestreepte bel", "bell with cancellation stroke dempen geen geen geluid geluid uit niet toegestaan stil stilte"),
        e("🎵", "musical note", "muzieknoot", "achtste noten muziek noot"),
        e("🎶", "musical notes", "muzieknoten", "multiple musical notes achtste noten geluid muziek noot noten"),
        e("⭐", "star", "witte middelgrote ster", "white medium star"),
        e("🌟", "glowing star", "stralende ster", "fonkelen fonkelend schitteren schitterend schittering stralen"),
        e("✨", "sparkles", "sterretjes", "* glinsteren glinsterende sterren ster"),
        e("⚡", "high voltage", "hoog voltage", "high voltage sign bliksem donderslag elektriciteit elektrisch gevaar schok spanning"),
        e("🔥", "fire", "vuur", "brand heet hulpmiddel vlam"),
        e("💡", "light bulb", "gloeilamp", "electric light bulb elektrisch idee lamp licht peertje strip"),
        e("🆗", "ok button", "ok-knop", "squared ok knop ok oké"),
        e("🆕", "new button", "new-knop", "squared new knop new"),
        e("🆒", "cool button", "cool-knop", "squared cool cool knop"),
        e("🔴", "red circle", "rode cirkel", "large red circle geometrisch rood"),
        e("🟠", "orange circle", "oranje cirkel", "large orange circle"),
        e("🟡", "yellow circle", "gele cirkel", "large yellow circle geel"),
        e("🟢", "green circle", "groene cirkel", "large green circle groen"),
        e("🔵", "blue circle", "blauwe cirkel", "large blue circle blauw geometrisch"),
        e("🟣", "purple circle", "paarse cirkel", "large purple circle paars"),
        e("⚫", "black circle", "zwarte cirkel", "medium black circle geometrisch zwart"),
        e("⚪", "white circle", "witte cirkel", "medium white circle geometrisch wit"),
        e("🟥", "red square", "rood vierkant", "large red square kaart penalty"),
        e("🟩", "green square", "groen vierkant", "large green square"),
        e("🟦", "blue square", "blauw vierkant", "large blue square"),
        e("⬛", "black large square", "groot zwart vierkant", "geometrisch"),
        e("▶️", "play button", "knop voor afspelen", "black right-pointing triangle driehoek pijl rechts"),
        e("⏸️", "pause button", "pauzeknop", "double vertical bar dubbel knop pauze streep verticaal"),
        e("⏹️", "stop button", "knop voor stoppen", "black square for stop vierkant"),
        e("⏺️", "record button", "knop voor opnemen", "black circle for record rondje"),
        e("⏩", "fast-forward button", "knop voor snel vooruitspoelen", "black right-pointing double triangle dubbel pijl vooruit"),
        e("⏪", "fast reverse button", "knop voor versneld terugspoelen", "black left-pointing double triangle dubbele pijl links links pijl"),
        e("🔁", "repeat button", "knop voor herhalen", "clockwise rightwards and leftwards open circle arrows met de klok mee pijl"),
        e("🔀", "shuffle tracks button", "knop voor shuffle", "twisted rightwards arrows gekruist nummers pijl"),
        e("⬆️", "up arrow", "pijl omhoog", "upwards black arrow noord richting windrichting"),
        e("⬇️", "down arrow", "pijl omlaag", "downwards black arrow richting windrichting zuid"),
        e("⬅️", "left arrow", "pijl naar links", "leftwards black arrow richting west windrichting"),
        e("➡️", "right arrow", "pijl naar rechts", "black rightwards arrow oost richting windrichting"),
    ],
    // Animals and nature
    &[
        e("🐶", "dog face", "hondengezicht", "dier gezicht hond huisdier puppy puppy’s schattig"),
        e("🐱", "cat face", "kattengezicht", "dier gezicht huisdier kat kitten"),
        e("🐭", "mouse face", "muizengezicht", "dier gezicht muis"),
        e("🐹", "hamster", "hamster", "hamster face dier gezicht huisdier"),
        e("🐰", "rabbit face", "konijnengezicht", "dier gezicht huisdier konijn"),
        e("🦊", "fox", "vos", "fox face dier gezicht"),
        e("🐻", "bear", "beer", "bear face dier gezicht grizzly grommen honing"),
        e("🐼", "panda", "panda", "panda face bamboe dier gezicht"),
        e("🐨", "koala", "koala", "australië beer buideldier dier down gezicht under"),
        e("🐯", "tiger face", "tijgergezicht", "dier gezicht groot kat roofdier tijger"),
        e("🦁", "lion", "leeuw", "lion face alfa brul dier gezicht leo manen orde safari sterk sterrenbeeld"),
        e("🐮", "cow face", "koeiengezicht", "boe boerderij dier gezicht koe melk"),
        e("🐷", "pig face", "varkensgezicht", "boerderij dier gezicht spek varken"),
        e("🐸", "frog", "kikker", "frog face dier gezicht"),
        e("🐵", "monkey face", "apengezicht", "aap banaan dier gezicht"),
        e("🙈", "see-no-evil monkey", "geen kwaad zien", "aap beschaamd dier gebaar gezicht niet niet kijken schaamte uit den boze verboden verlegen wil niet zien zie"),
        e("🙉", "hear-no-evil monkey", "geen kwaad horen", "aap dier gebaar geheim gezicht luisteren niet uit den boze verboden wil niet horen"),
        e("🙊", "speak-no-evil monkey", "geen kwaad spreken", "aap gebaar geheim gezicht niet oeps stiekem uit den boze verboden"),
        e("🐔", "chicken", "kip", "dier gevogelte"),
        e("🐧", "penguin", "pinguïn", "antarctica dier vogel"),
        e("🐦", "bird", "vogel", "dier duif"),
        e("🐤", "baby chick", "kuikentje", "baby dier gevogelte kuiken vogel"),
        e("🦆", "duck", "eend", "dier vogel woerd"),
        e("🦅", "eagle", "adelaar", "dier ornithologie vogel"),
        e("🦉", "owl", "uil", "dier vogel wijs wijsheid"),
        e("🦇", "bat", "vleermuis", "dier vampier"),
        e("🐺", "wolf", "wolf", "wolf face dier gezicht"),
        e("🐗", "boar", "zwijn", "dier varken"),
        e("🐴", "horse face", "paardengezicht", "boerderij dier dressuur gezicht paard paarden"),
        e("🦄", "unicorn", "eenhoorn", "unicorn face gezicht"),
        e("🐝", "honeybee", "honingbij", "bij dier hommel honing insect lente natuur"),
        e("🐛", "bug", "insect", "beestje dier tuin"),
        e("🦋", "butterfly", "vlinder", "insect mooi"),
        e("🐌", "snail", "slak", "dier escargot naaktslak natuur tuin"),
        e("🐞", "lady beetle", "lieveheersbeestje", "dier insect kever lieveheersbeest natuur tuin"),
        e("🐜", "ant", "mier", "dier insect tuin"),
        e("🐢", "turtle", "schildpad", "dier waterschildpad"),
        e("🐍", "snake", "slang", "dier dierenriem drager ophiuchus serpent"),
        e("🦎", "lizard", "hagedis", "dier reptiel"),
        e("🐙", "octopus", "octopus", "dier oceaan wezen"),
        e("🦑", "squid", "inktvis", "dier voedsel weekdier"),
        e("🦀", "crab", "krab", "dierenriem kreeft"),
        e("🐠", "tropical fish", "tropische vis", "dier tropisch vissen"),
        e("🐟", "fish", "vis", "dier eten pisces sterrenbeeld vissen"),
        e("🐬", "dolphin", "dolfijn", "dier flipper oceaan strand"),
        e("🐳", "spouting whale", "spuitende walvis", "dier gezicht oceaan spuitend strand"),
        e("🐋", "whale", "walvis", "dier oceaan strand"),
        e("🦈", "shark", "haai", "dier vis"),
        e("🐘", "elephant", "olifant", "dier"),
        e("🦒", "giraffe", "giraffe", "giraffe face dier vlekken"),
        e("🐪", "camel", "dromedaris", "dromedary camel bult dier één kameel woestijn"),
        e("🐄", "cow", "koe", "boe boerderij dier dieren melk"),
        e("🐑", "ewe", "ooi", "sheep blaten boerderij dier lam schaap vrouwelijk wol wollig"),
        e("🐐", "goat", "geit", "boerderij capricorn dier melk sterrenbeeld"),
        e("🐕", "dog", "hond", "dier dieren honden huisdier"),
        e("🐈", "cat", "kat", "dier dieren huisdier katten kitten"),
        e("🐓", "rooster", "haan", "dier ornithologie vogel"),
        e("🦔", "hedgehog", "egel", "dier stekelig"),
        e("🐾", "paw prints", "pootafdrukken", "afdruk poot poten"),
        e("🌵", "cactus", "cactus", "droogte natuur plant woestijn"),
        e("🎄", "christmas tree", "kerstboom", "boom feest kerstmis viering"),
        e("🌲", "evergreen tree", "naaldboom", "boom bos dennenboom kerst"),
        e("🌳", "deciduous tree", "loofboom", "boom bos groen habitat verliezen"),
        e("🌴", "palm tree", "palmboom", "boom palm plant strand tropisch"),
        e("🌱", "seedling", "zaailing", "jong plant spruit stekje"),
        e("🌿", "herb", "kruid", "blad plant"),
        e("🍀", "four leaf clover", "klavertjevier", "4 blad geluk iers klaver plant vier"),
        e("🍁", "maple leaf", "esdoornblad", "blad esdoorn vallend"),
        e("🍂", "fallen leaf", "vallende bladeren", "blad gevallen herfst vallend"),
        e("🍃", "leaf fluttering in wind", "blad in de wind", "blazen fladderen"),
        e("🌷", "tulip", "tulp", "bloem bloesem groei plant"),
        e("🌹", "rose", "roos", "bloem elegant liefde plant rood schoonheid valentijn"),
        e("🌺", "hibiscus", "hibiscus", "bloem plant"),
        e("🌸", "cherry blossom", "kersenbloesem", "bloem bloesem kers lente plant voorjaar"),
        e("🌼", "blossom", "bloesem", "bloem boterbloem paardenbloem plant"),
        e("🌻", "sunflower", "zonnebloem", "bloem buiten plant zon"),
        e("🌞", "sun with face", "zon met gezicht", "helder warm weer zonneschijn"),
        e("🌝", "full moon face", "volle maan met gezicht", "full moon with face avond helder heldere maan ruimte vol"),
        e("🌛", "first quarter moon face", "maan met gezicht in eerste kwartier", "first quarter moon with face avond ruimte slapen"),
        e("🌍", "globe showing europe-africa", "wereldbol met europa-afrika", "earth globe europe-africa aarde afrika europa wereld"),
        e("🌈", "rainbow", "regenboog", "genderqueer glbt homoseksueel lesbisch lgbt lgbtq lgtbqia lhbt natuur pride queer regen transgender weer"),
        e("☀️", "sun", "zon", "black sun with rays felle zon helder stralen weer zonnig"),
        e("⛅", "sun behind cloud", "zon achter wolk", "weer zon achter wolken"),
        e("☁️", "cloud", "wolk", "weer"),
        e("🌧️", "cloud with rain", "wolk met regen", "weer"),
        e("⛈️", "cloud with lightning and rain", "wolk met bliksem en regen", "thunder cloud and rain onweer weer"),
        e("🌩️", "cloud with lightning", "wolk met bliksem", "weer"),
        e("❄️", "snowflake", "sneeuwvlok", "koud sneeuw weer"),
        e("☃️", "snowman", "sneeuwpop", "koud sneeuw weer"),
        e("⛄", "snowman without snow", "sneeuwpop zonder sneeuwvlokken", "koud sneeuw"),
        e("🌊", "water wave", "golf", "golfsurfen golven japan kanagawa oceaan surfen water weer zee"),
        e("💧", "droplet", "druppel", "bedroefd koud strip water weer zweet"),
        e("☔", "umbrella with rain drops", "paraplu met regendruppels", "druppels kleding regen weer"),
        e("🌙", "crescent moon", "maansikkel", "avond halvemaan maan ramadan ruimte sikkel slapen"),
        e("🌪️", "tornado", "tornado", "cloud with tornado storm weer wervelwind wolk"),
        e("🌫️", "fog", "mist", "bewolkt weer wolk"),
    ],
    // Food and drink
    &[
        e("🍏", "green apple", "groene appel", "fruit groen"),
        e("🍎", "red apple", "rode appel", "dieet fruit gezondheid rijp rood voedsel"),
        e("🍐", "pear", "peer", "fruit"),
        e("🍊", "tangerine", "mandarijn", "c citrus fruit nectarine sinaasappel vitamine"),
        e("🍋", "lemon", "citroen", "citrus fruit zuur"),
        e("🍌", "banana", "banaan", "fruit kalium"),
        e("🍉", "watermelon", "watermeloen", "fruit"),
        e("🍇", "grapes", "druiven", "dionysus druif fruit"),
        e("🍓", "strawberry", "aardbei", "bes fruit"),
        e("🍈", "melon", "meloen", "fruit kanteloep"),
        e("🍒", "cherries", "kersen", "bessen fruit kers rood"),
        e("🍑", "peach", "perzik", "fruit"),
        e("🥭", "mango", "mango", "eten fruit tropisch"),
        e("🍍", "pineapple", "ananas", "eten fruit tropisch voedsel"),
        e("🥥", "coconut", "kokosnoot", "eten palm palmboom pina colada voedsel"),
        e("🥝", "kiwi fruit", "kiwi", "kiwifruit fruit voedsel"),
        e("🍅", "tomato", "tomaat", "fruit groente voedsel"),
        e("🥑", "avocado", "avocado", "fruit voedsel"),
        e("🥦", "broccoli", "broccoli", "kool wild"),
        e("🥕", "carrot", "wortel", "groente voedsel"),
        e("🌽", "ear of corn", "maïskolf", "ear of maize boerderij doolhof gewassen kolf maïs"),
        e("🌶️", "hot pepper", "hete peper", "heet"),
        e("🥒", "cucumber", "komkommer", "augurk eten groente"),
        e("🥔", "potato", "aardappel", "groente voedsel"),
        e("🍞", "bread", "brood", "eten koolhydraten tarwe voedsel"),
        e("🥐", "croissant", "croissant", "brood eten frans ontbijt voedsel"),
        e("🥖", "baguette bread", "stokbrood", "brood eten frans"),
        e("🧀", "cheese wedge", "stuk kaas", "plak"),
        e("🥚", "egg", "ei", "ontbijt voedsel"),
        e("🍳", "cooking", "koken", "bakken ei gemakkelijk ontbijt pan restaurant spiegelei"),
        e("🥞", "pancakes", "pannenkoeken", "crêpe eten flensje ontbijt pannenkoek"),
        e("🥓", "bacon", "bacon", "eten ontbijt spek vlees"),
        e("🍗", "poultry leg", "kippenpoot", "bot gevogelte honger kalkoen kip poot"),
        e("🍖", "meat on bone", "vlees met bot", ""),
        e("🌭", "hot dog", "hotdog", "braadworst frankfurter knakworst worst"),
        e("🍔", "hamburger", "hamburger", "burger eten fastfood honger"),
        e("🍟", "french fries", "patat", "eten fastfood frans frietjes"),
        e("🍕", "pizza", "pizzapunt", "slice of pizza eten honger kaas pepperoni pizza punt"),
        e("🥪", "sandwich", "boterham", "brood sandwich"),
        e("🌮", "taco", "taco", "mexicaans"),
        e("🌯", "burrito", "burrito", "mexicaans wrap"),
        e("🥗", "green salad", "groene salade", "eten groen"),
        e("🍝", "spaghetti", "spaghetti", "eten gehaktballen pasta restaurant"),
        e("🍜", "steaming bowl", "dampende kom", "chopsticks dampend eten noedels pho ramen soep"),
        e("🍲", "pot of food", "stoofschotel", "pan soep voedsel"),
        e("🍛", "curry rice", "curry en rijst", "curry and rice voedsel"),
        e("🍣", "sushi", "sushi", "eten"),
        e("🍱", "bento box", "bentobox", "bento box voedsel"),
        e("🍤", "fried shrimp", "gefrituurde garnaal", "garnalen gefrituurd tempura"),
        e("🍙", "rice ball", "rijstballetje", "balletje eten japans rijst"),
        e("🍚", "cooked rice", "gekookte rijst", "gekookt voedsel"),
        e("🍦", "soft ice cream", "softijs", "dessert eten ijs restaurant room zoet"),
        e("🍰", "shortcake", "cake", "dessert gebak plak zandgebak zoet"),
        e("🎂", "birthday cake", "verjaardagstaart", "dessert gebak gelukkig taart verjaardag viering zoet"),
        e("🧁", "cupcake", "cupcake", "bakkerij dessert hagelslag suiker traktatie zoet"),
        e("🍮", "custard", "vla", "dessert pudding zoet"),
        e("🍭", "lollipop", "lolly", "dessert eten snoep voedsel zoet"),
        e("🍬", "candy", "snoep", "dessert eten gaatjes voedsel wikkel zoet"),
        e("🍫", "chocolate bar", "chocoladereep", "chocolade dessert halloween reep snoep zoetekauw"),
        e("🍿", "popcorn", "popcorn", "film maïs pop"),
        e("🍩", "doughnut", "donut", "dessert eten voedsel zoet"),
        e("🍪", "cookie", "koekje", "chip chocolade dessert zoet"),
        e("☕", "hot beverage", "warme drank", "café cafeïne chai drinken koffie ochtend stomen thee warm"),
        e("🍵", "teacup without handle", "theekopje zonder oor", "drankje drinken kop thee"),
        e("🥤", "cup with straw", "beker met rietje", "drinken frisdrank sap water"),
        e("🍶", "sake", "sake", "sake bottle and cup bar café drankje drinken fles kopje"),
        e("🍺", "beer mug", "bierglas", "alcohol bar bier café drinken duitsland glas oktoberfest pils pint"),
        e("🍻", "clinking beer mugs", "klinkende bierglazen", "alcohol bar bier café drinken glas proosten proostende bierglazen"),
        e("🥂", "clinking glasses", "klinkende glazen", "drinken glas klinken toosten vieren"),
        e("🍷", "wine glass", "wijnglas", "alcohol bar café drankje drinken glas restaurant wijn"),
        e("🥃", "tumbler glass", "tumblerglas", "glas likeur shot tumbler whiskey whisky"),
        e("🍸", "cocktail glass", "cocktailglas", "alcohol bar café cocktail drinken glas mad men martini"),
    ],
    // Activities and travel
    &[
        e("⚽", "soccer ball", "voetbal", "bal futsal messi ronaldo sport"),
        e("🏀", "basketball", "basketbal", "basketball and hoop bal basket sport"),
        e("🏈", "american football", "american football", "amerikaans bal sport super bowl"),
        e("⚾", "baseball", "honkbal", "bal sport"),
        e("🎾", "tennis", "tennis", "tennis racquet and ball bal sport tennisbal tennisracket"),
        e("🏐", "volleyball", "volleybal", "bal wedstrijd"),
        e("🏉", "rugby football", "rugby", "bal football sport voetbal"),
        e("🎱", "pool 8 ball", "biljart", "billiards 8 8 ball 8-ball acht bal pool spel"),
        e("🏓", "ping pong", "pingpong", "table tennis paddle and ball bal bat batje sport tafeltennis wedstrijd"),
        e("🏸", "badminton", "badminton", "badminton racquet and shuttlecock badmintonracket en shuttle pluimbal racket shuttle sport wedstrijd"),
        e("⛳", "flag in hole", "vlag in hole", "golf sport"),
        e("🏒", "ice hockey", "ijshockeystick en puck", "ice hockey stick and puck ijs ijshockey sport stick wedstrijd"),
        e("🚴", "person biking", "fietsende persoon", "bicyclist fiets fietsen fietser sport wielrennen"),
        e("🏊", "person swimming", "zwemmende persoon", "swimmer freestyle sport triatlon zwemmen zwemmer"),
        e("🏄", "person surfing", "surfer", "surfer golf golven oceaan sport strand surfen surfende persoon zee"),
        e("⛷️", "skier", "skiër", "ski sneeuw"),
        e("🏂", "snowboarder", "snowboarder", "ski sneeuw snowboard sport"),
        e("🏋️", "person lifting weights", "gewichtheffer", "weight lifter bodybuilder gewicht heffer krachtsport krachttraining sport sportschool sterk trainen work-out"),
        e("🧘", "person in lotus position", "persoon in lotushouding", "benen gekruist kleermakerszit meditatie ontspannen relax yoga zen"),
        e("🏆", "trophy", "trofee", "beker gewonnen kampioen overwinning prijs winnaar"),
        e("🥇", "1st place medal", "medaille 1e plaats", "first place medal eerste gewonnen goud gouden winnaar"),
        e("🥈", "2nd place medal", "medaille 2e plaats", "second place medal tweede tweede plaats zilver"),
        e("🥉", "3rd place medal", "medaille 3e plaats", "third place medal brons bronzen derde derde plaats"),
        e("🏅", "sports medal", "sportmedaille", "eerste eerste plaats gewonnen medaille medaille 1e plaats medaille met ster winnaar"),
        e("🎉", "party popper", "feestknaller", "confetti feest hoera jarig knaller partypopper verjaardag viering"),
        e("🎊", "confetti ball", "confettibal", "bal confetti feest hoera jarig verjaardag viering"),
        e("🎈", "balloon", "ballon", "feest jarig verjaardag vieren viering"),
        e("🎁", "wrapped gift", "ingepakt cadeau", "wrapped present cadeautje cadeauverpakking met strik feest verpakking"),
        e("🎀", "ribbon", "strik", "feest roze lint viering"),
        e("🎃", "jack-o-lantern", "halloweenlantaarn", "feest halloween lampion lantaarn pompoen pompoenlantaarn sint maarten"),
        e("🎿", "skis", "ski’s", "ski and ski boot laars en skis ski skiën skis skischoen sneeuw sport wintersport"),
        e("🎆", "fireworks", "vuurwerk", "feest jaarwisseling knal oud en nieuw oudejaarsavond vermaak viering"),
        e("🎇", "sparkler", "sterretje", "firework sparkler afsteken feest jaarwisseling knal oud en nieuw oudejaarsavond viering vuurwerk vuurwerksterretje"),
        e("🎮", "video game", "videogame", "controller game gamecontroller playstation spel videospel xbox"),
        e("🎲", "game die", "dobbelsteen", "dobbelen dobbelstenen spel yahtzee"),
        e("🧩", "puzzle piece", "puzzelstukje", "jigsaw puzzle piece aanwijzing gekoppeld legpuzzel passen passend puzzel schakel stukje"),
        e("🎨", "artist palette", "schilderspalet", "creatief kleurrijk kunst kunstzinnig museum palet schilderen schilderij"),
        e("🎬", "clapper board", "klapbord", "actie entertainment film filmklapper filmset klapper opnames"),
        e("🎤", "microphone", "microfoon", "geluid karaoke muziek zingen"),
        e("🎧", "headphone", "hoofdtelefoon", "geluid koptelefoon oordopje"),
        e("🎸", "guitar", "gitaar", "instrument muziek muziekinstrument strat stratocaster"),
        e("🎹", "musical keyboard", "piano", "instrument keyboard muziek muziekinstrument"),
        e("🎺", "trumpet", "trompet", "instrument muziek muziekinstrument"),
        e("🎻", "violin", "viool", "instrument muziek muziekinstrument stradivarius"),
        e("🥁", "drum", "trommel", "drum with drumsticks drummen drums drumsticks muziek muziekinstrument trommelen trommelstokken"),
        e("🎭", "performing arts", "toneelkunsten", "kunst masker maskers optreden theater toneel toneelkunst treurspel"),
        e("🎯", "bullseye", "directe treffer", "direct hit bull’s eye bullseye darts doelwit in de roos spel sport voltreffer"),
        e("🎳", "bowling", "bowlen", "bal spel sport strike"),
        e("🚗", "automobile", "auto", "automobiel rijden vervoermiddel voertuig"),
        e("🚕", "taxi", "taxi", "taxichauffeur uber vervoermiddel voertuig"),
        e("🚌", "bus", "bus", "schoolbus vervoermiddel voertuig"),
        e("🚎", "trolleybus", "trolleybus", "bus tram trolley vervoermiddel voertuig"),
        e("🏎️", "racing car", "raceauto", "auto formule 1 racen racewagen vervoermiddel voertuig vroem"),
        e("🚓", "police car", "politieauto", "auto hulpdienst politie politiewagen vervoermiddel voertuig"),
        e("🚑", "ambulance", "ambulance", "hulpdienst spoed vervoermiddel voertuig"),
        e("🚒", "fire engine", "brandweerauto", "auto brand hulpdienst spoed vervoermiddel voertuig"),
        e("🚚", "delivery truck", "bestelbus", "bestelwagen bezorging bus levering pakketdienst truck vervoermiddel voertuig"),
        e("🚜", "tractor", "tractor", "trekker vervoermiddel voertuig"),
        e("🚲", "bicycle", "fiets", "fietsen rijwiel spinning vervoermiddel voertuig"),
        e("🛵", "motor scooter", "scooter", "brommer motor vervoermiddel voertuig"),
        e("🏍️", "motorcycle", "motor", "racing motorcycle racen vervoermiddel voertuig"),
        e("🚂", "locomotive", "locomotief", "steam locomotive reizen spoor spoorweg stoom stoomtrein trein vervoermiddel voertuig"),
        e("🚆", "train", "trein", "aankomst spoor vertrek vervoermiddel voertuig"),
        e("🚇", "metro", "metro", "ondergrondse vervoermiddel voertuig"),
        e("🚊", "tram", "tram", "trolleybus vervoermiddel voertuig"),
        e("✈️", "airplane", "vliegtuig", "luchtvaartuig reizen vervoermiddel vliegen vliegmachine"),
        e("🛫", "airplane departure", "vertrek van vliegtuig", "inchecken opstijgen vertrekken vervoermiddel vliegmachine voertuig"),
        e("🛬", "airplane arrival", "aankomst van vliegtuig", "airplane arriving aankomen landen landing vervoermiddel vliegmachine voertuig"),
        e("🚀", "rocket", "raket", "lancering ruimte ruimtereis vervoermiddel voertuig"),
        e("🛸", "flying saucer", "vliegende schotel", "aliens buitenaards buitenaardse wezens science fiction ufo vervoermiddel voertuig"),
        e("🚁", "helicopter", "helikopter", "roflcopter roflkopter vervoermiddel voertuig"),
        e("⛵", "sailboat", "zeilboot", "boot jacht jachthaven vaartuig vervoermiddel zee"),
        e("🚢", "ship", "schip", "boot passagier passagiersschip titanic vaartuig"),
        e("⚓", "anchor", "anker", "hulpmiddel schip"),
        e("⛽", "fuel pump", "benzinestation", "benzine benzinepomp brandstof pomp station"),
        e("🚦", "vertical traffic light", "verticaal verkeerslicht", "kruising licht stoplicht verkeer verkeerslichten"),
        e("🗺️", "world map", "wereldkaart", "kaart wereld"),
        e("🗽", "statue of liberty", "vrijheidsbeeld", "beeld new york nyc vrijheid"),
        e("🗼", "tokyo tower", "tokio-toren", "tokio tokiotoren toren"),
        e("🏰", "castle", "kasteel", "european castle europees gebouw middeleeuwen"),
        e("🏠", "house", "huis", "house building gebouw settelen thuis villa voorstad vrijstaande woning"),
        e("🏡", "house with garden", "huis met tuin", "gebouw huisje boompje beestje settelen thuis voorstad vrijstaande woning"),
        e("🏢", "office building", "kantoorgebouw", "gebouw kantoorbaan werk"),
        e("🏖️", "beach with umbrella", "strand met parasol", ""),
        e("🏝️", "desert island", "onbewoond eiland", ""),
        e("🏔️", "snow-capped mountain", "berg met besneeuwde toppen", "snow capped mountain koud sneeuw"),
        e("⛺", "tent", "tent", "kamperen"),
        e("🌋", "volcano", "vulkaan", "berg lava magma natuur vulkaanuitbarsting"),
        e("🏙️", "cityscape", "stadsgezicht", "flatgebouwen gebouw metropool miljoenenstad stad"),
        e("🌅", "sunrise", "zonsopgang", "ochtend zon"),
        e("🌄", "sunrise over mountains", "zonsopgang in de bergen", "berg ochtend zon"),
        e("🌉", "bridge at night", "brug bij nacht", "avond nachtelijke brug"),
        e("🎡", "ferris wheel", "reuzenrad", "kermis pretpark rad"),
        e("🎢", "roller coaster", "achtbaan", "baan pretpark"),
        e("⛲", "fountain", "fontein", ""),
        e("🏁", "chequered flag", "geblokte vlag", "finish formule 1 geblokt racen sport"),
    ],
    // Objects
    &[
        e("⌚", "watch", "horloge", "klok polshorloge tijd"),
        e("📱", "mobile phone", "mobiele telefoon", "bellen communicatie mobiel smartphone"),
        e("💻", "laptop", "laptop", "personal computer computer notebook pc personal computer"),
        e("⌨️", "keyboard", "toetsenbord", "computer"),
        e("🖥️", "desktop computer", "desktop", "beeldscherm computer monitor"),
        e("🖨️", "printer", "printer", "afdrukken computer"),
        e("🖱️", "computer mouse", "computermuis", "three button mouse computer muis"),
        e("💾", "floppy disk", "floppydisk", "computer disk diskette floppy opslaan"),
        e("💿", "optical disk", "optische schijf", "optical disc blu-ray cd cd-rom computer dvd optisch"),
        e("📷", "camera", "camera", "fotocamera fotograferen selfie snap video"),
        e("📹", "video camera", "videocamera", "camcorder camera video"),
        e("🎥", "movie camera", "filmcamera", "bioscoop bollywood camera film hollywood opnemen"),
        e("📞", "telephone receiver", "telefoonhoorn", "bellen hoorn telefoon"),
        e("☎️", "telephone", "telefoon", "black telephone rode telefoon met hoorn vaste telefoon"),
        e("📺", "television", "tv", "beeld beeldbuis televisie"),
        e("📻", "radio", "radio", "entertainment muziek"),
        e("⏰", "alarm clock", "wekker", "alarm klok tijd"),
        e("⏳", "hourglass not done", "zandloper met stromend zand", "hourglass with flowing sand tijd timer"),
        e("⌛", "hourglass done", "zandloper", "hourglass tijd timer zand"),
        e("🔋", "battery", "batterij", ""),
        e("🔌", "electric plug", "stekker", "elektriciteit elektrisch"),
        e("💸", "money with wings", "vliegend geld", "bankbiljet biljet briefgeld dollar geld met vleugels vleugels vliegen vliegend bankbiljet"),
        e("💵", "dollar banknote", "dollarbiljet", "banknote with dollar sign bankbiljet biljet briefgeld briefje dollar geld valuta"),
        e("💶", "euro banknote", "eurobiljet", "banknote with euro sign bankbiljet biljet briefgeld briefje euro geld valuta"),
        e("💳", "credit card", "creditcard", "bank betaalkaart geld kaart krediet pinpas"),
        e("💎", "gem stone", "edelsteen", "bruiloft diamant juweel romantiek trouwen verloving"),
        e("🔧", "wrench", "moersleutel", "engelse sleutel gereedschap schroefsleutel"),
        e("🔨", "hammer", "hamer", "gereedschap timmeren"),
        e("🛠️", "hammer and wrench", "hamer en moersleutel", "gereedschap klussen"),
        e("⚙️", "gear", "tandwiel", "gereedschap instellingen radertje tandrad"),
        e("🔩", "nut and bolt", "bout en moer", "gereedschap"),
        e("🧰", "toolbox", "gereedschapskist", "doos gereedschap kist monteur rode kist"),
        e("🔑", "key", "sleutel", "beveiligd op slot openen wachtwoord"),
        e("🗝️", "old key", "oude sleutel", "aanwijzing oud ouderwetse sleutel slot"),
        e("🔒", "locked", "slot", "lock gesloten slot privé"),
        e("🔓", "unlocked", "geopend hangslot", "open lock gekraakt slot open open slot openen"),
        e("🚪", "door", "deur", "achterdeur gesloten deur voordeur"),
        e("🛏️", "bed", "bed", "hotel slapen"),
        e("🛋️", "couch and lamp", "bank en lamp", "hotel sofa"),
        e("🚿", "shower", "douche", "douchekop water"),
        e("🛁", "bathtub", "badkuip", "bad badkuip met douche"),
        e("🧹", "broom", "bezem", "bezemsteel heks schoonmaken vegen"),
        e("🧺", "basket", "mand", "boeren landbouw oogsten picknick wasgoed wasmand"),
        e("🧻", "roll of paper", "rol papier", "closetrol keukenrol papieren handdoek toiletpapier toiletrol wc-papier wc-rol"),
        e("🧼", "soap", "zeep", "bar of soap baden inzepen schoon schoonmaken schuim stuk zeep wassen zeepbakje zeephouder"),
        e("🛒", "shopping cart", "winkelwagen", "shopping trolley boodschappen shoppen wagen wagentje winkelen"),
        e("🎒", "backpack", "schooltas", "school satchel boekentas rugzak school tas"),
        e("👓", "glasses", "bril", "eyeglasses bijziend brillen kleding oog verziend zien zonnebril"),
        e("🕶️", "sunglasses", "zonnebril", "dark sunglasses bril brillen donker oog"),
        e("👔", "necktie", "stropdas", "formeel kleding overhemd pak"),
        e("👕", "t-shirt", "t-shirt", "blauw shirt kleding kraag poloshirt shirt vrijetijdskleding"),
        e("👖", "jeans", "spijkerbroek", "broek jeans kleding"),
        e("👗", "dress", "jurk", "blauwe jurk dansen kleding kledingstuk sjiek winkelen"),
        e("👠", "high-heeled shoe", "schoen met hoge hak", "kleding naaldhak pump stiletto vrouw"),
        e("👟", "running shoe", "sportschoen", "athletic shoe atletiek hardlopen kleding rennen schoen sneaker sporten"),
        e("🎩", "top hat", "hoge hoed", "fancy formeel goochelen goochelhoed hoog kleding"),
        e("🧢", "billed cap", "pet", "baseballcap hoofddeksel"),
        e("💄", "lipstick", "lippenstift", "afspraakje cosmetica date make-up opmaken"),
        e("💍", "ring", "ring", "bruiloft diamant glinsteren romantiek schitteren trouwen verloving"),
        e("💼", "briefcase", "aktentas", "aktetas boekentas handtas kantoor"),
        e("✉️", "envelope", "envelop", "brief e-mail mail"),
        e("📧", "e-mail", "e-mail", "e-mail symbol brief mail post"),
        e("📨", "incoming envelope", "inkomende post", "binnengekomen brief e-mail elektronische post envelop inkomend mail ontvangen"),
        e("📩", "envelope with arrow", "envelop met pijl", "envelope with downwards arrow above brief communicatie e-mail omlaag post uitgaand verzenden verzonden"),
        e("📤", "outbox tray", "postvak uit", "brief mail post uitgaand verzonden"),
        e("📥", "inbox tray", "postvak in", "brief inkomend mail ontvangen post"),
        e("📦", "package", "pakket", "bezorging dichtgeplakte doos doos pakketje"),
        e("📫", "closed mailbox with raised flag", "gesloten brievenbus met vlaggetje omhoog", "post postbus"),
        e("📮", "postbox", "brievenbus", "brief posten brievenbus met brief post postbus"),
        e("📝", "memo", "memo", "aantekeningen opmerkingen papier potlood"),
        e("✏️", "pencil", "potlood", ""),
        e("🖊️", "pen", "pen", "lower left ballpoint pen ballpoint balpen"),
        e("📎", "paperclip", "paperclip", "clip"),
        e("📌", "pushpin", "punaise", "speld"),
        e("📍", "round pushpin", "ronde speld", "kaart kopspeld locatie"),
        e("✂️", "scissors", "schaar", "black scissors gereedschap knippen"),
        e("📁", "file folder", "bestandsmap", "bestand map"),
        e("📂", "open file folder", "geopende map", "bestand geopende bestandsmap open"),
        e("📅", "calendar", "kalender", "datum"),
        e("📆", "tear-off calendar", "scheurkalender", "kalender"),
        e("📇", "card index", "kaartindex", "index kaart rolodex systeemkaarten"),
        e("📈", "chart increasing", "stijgende trend", "chart with upwards trend diagram grafiek grafiek met stijgende trend groei positief stijgend"),
        e("📉", "chart decreasing", "dalende trend", "chart with downwards trend dalend daling diagram grafiek grafiek met dalende trend negatief"),
        e("📊", "bar chart", "staafdiagram", "diagram grafiek staaf staafgrafiek"),
        e("📋", "clipboard", "klembord", "notities to-dolijst"),
        e("📄", "page facing up", "pagina met bovenzijde omhoog", "bladzijde document"),
        e("📃", "page with curl", "omkrullende pagina", "bladzijde document half opgerold papier krul pagina met krul papier"),
        e("📑", "bookmark tabs", "bladwijzertabs", "bladwijzer bladwijzers markering tabbladen tabs"),
        e("📚", "books", "boeken", "boek educatie kennis lezen onderwijs opleiding school"),
        e("📖", "open book", "geopend boek", "open"),
        e("🔖", "bookmark", "bladwijzer", "markering"),
        e("🔗", "link", "schakels", "link symbol twee ringen"),
        e("🔍", "magnifying glass tilted left", "vergrootglas naar links gericht", "left-pointing magnifying glass gereedschap glas vergroten zoeken"),
        e("🔎", "magnifying glass tilted right", "vergrootglas naar rechts gericht", "right-pointing magnifying glass gereedschap glas vergroten zoeken"),
        e("💊", "pill", "pil", "dokter geneeskunde medicatie medicijn vitamine ziek"),
        e("🩺", "stethoscope", "stethoscoop", "arts dokter geneeskunde hart medicijnen ziekenhuis"),
    ],
];

/// Whether the picker shows the Dutch names, as the interface is in Dutch.
static DUTCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn entry(emoji: &Emoji) -> crate::EmojiEntry {
    let dutch = DUTCH.load(std::sync::atomic::Ordering::Relaxed);
    crate::EmojiEntry {
        glyph: emoji.glyph.into(),
        name: if dutch { emoji.name_nl } else { emoji.name }.into(),
    }
}

/// Give the composer's emoji picker its tabs and its search.
pub(crate) fn install(app: &crate::AppWindow) {
    use slint::{ComponentHandle as _, ModelRc, VecModel};
    let catalog = app.global::<crate::EmojiCatalog>();
    catalog.on_search(|query| {
        ModelRc::new(VecModel::from(
            search(query.as_str())
                .into_iter()
                .map(entry)
                .collect::<Vec<_>>(),
        ))
    });
    show_groups(app);
}

/// Name the emoji in `language`, the interface's language: Dutch names
/// for Dutch, else English. Both languages are searched either way.
pub(crate) fn set_language(app: &crate::AppWindow, language: &str) {
    let dutch = language == "nl";
    if DUTCH.swap(dutch, std::sync::atomic::Ordering::Relaxed) != dutch {
        show_groups(app);
    }
}

fn show_groups(app: &crate::AppWindow) {
    use slint::{ComponentHandle as _, ModelRc, VecModel};
    let groups: Vec<crate::EmojiGroup> = GROUPS
        .iter()
        .map(|group| crate::EmojiGroup {
            entries: ModelRc::new(VecModel::from(group.iter().map(entry).collect::<Vec<_>>())),
        })
        .collect();
    app.global::<crate::EmojiCatalog>()
        .set_groups(ModelRc::new(VecModel::from(groups)));
}

/// The emoji whose words start with every word of `query`, case ignored,
/// in English or Dutch. Emoji with a name that starts with the query come
/// first, then those a name matches elsewhere, then those only their
/// keywords match; each in picker order.
pub(crate) fn search(query: &str) -> Vec<&'static Emoji> {
    let query = query.trim().to_lowercase();
    let terms: Vec<&str> = query.split_whitespace().collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let all_prefixed = |text: &str| {
        terms
            .iter()
            .all(|term| text.split_whitespace().any(|word| word.starts_with(term)))
    };
    let mut found: Vec<(u8, &'static Emoji)> = GROUPS
        .iter()
        .flat_map(|group| group.iter())
        .filter_map(|emoji| {
            let names = [emoji.name, emoji.name_nl];
            let rank = if names.iter().any(|name| name.starts_with(query.as_str())) {
                0
            } else if names.iter().any(|name| all_prefixed(name)) {
                1
            } else if all_prefixed(&format!(
                "{} {} {}",
                emoji.name, emoji.name_nl, emoji.keywords
            )) {
                2
            } else {
                return None;
            };
            Some((rank, emoji))
        })
        .collect();
    // A stable sort keeps the picker's order within each rank.
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, emoji)| emoji).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glyphs(query: &str) -> Vec<&'static str> {
        search(query).into_iter().map(|emoji| emoji.glyph).collect()
    }

    #[test]
    fn a_word_finds_every_emoji_it_starts_a_word_of() {
        assert_eq!(glyphs("rolling"), ["🤣", "🙄"]);
        // Case is ignored, and "roll" also starts "roller coaster".
        assert_eq!(glyphs("ROLL"), ["🤣", "🎢", "🧻", "🙄"]);
    }

    #[test]
    fn names_that_start_with_the_query_come_first() {
        let found = search("heart");
        let first_other = found
            .iter()
            .position(|emoji| !emoji.name.starts_with("heart"))
            .unwrap();
        assert!(first_other > 0);
        assert!(
            found[first_other..]
                .iter()
                .all(|emoji| !emoji.name.starts_with("heart"))
        );
        let found = glyphs("heart");
        assert!(found.contains(&"❤️"));
        assert!(found.contains(&"😍"));
    }

    #[test]
    fn every_word_must_match_and_old_names_also_find() {
        assert_eq!(glyphs("thumbs up"), ["👍"]);
        assert_eq!(glyphs("face rolling"), ["🙄"]);
        assert_eq!(glyphs("heavy black heart"), ["❤️"]);
        assert!(glyphs("ear").iter().all(|glyph| *glyph != "❤️"));
    }

    #[test]
    fn dutch_names_and_keywords_also_find() {
        assert_eq!(glyphs("duim omhoog"), ["👍"]);
        assert_eq!(glyphs("rood hart"), ["❤️"]);
        assert!(glyphs("hond").contains(&"🐶"));
        let laughing = glyphs("lachen");
        assert!(laughing.contains(&"🤣"));
        // "rollende" in its Dutch name puts 🙄 before 🤣, whose keyword it is.
        assert_eq!(glyphs("rollen"), ["🙄", "🤣"]);
    }

    #[test]
    fn an_empty_or_unknown_query_finds_nothing() {
        assert!(glyphs("").is_empty());
        assert!(glyphs("   ").is_empty());
        assert!(glyphs("xyzzy").is_empty());
    }

    #[test]
    fn every_emoji_has_a_name_and_appears_once() {
        let mut seen = std::collections::HashSet::new();
        for emoji in GROUPS.iter().flat_map(|group| group.iter()) {
            assert!(!emoji.name.is_empty(), "{} has no name", emoji.glyph);
            assert!(
                !emoji.name_nl.is_empty(),
                "{} has no Dutch name",
                emoji.glyph
            );
            assert!(seen.insert(emoji.glyph), "{} appears twice", emoji.glyph);
        }
    }

    #[test]
    fn the_picker_gets_every_tab_and_searches_the_catalog() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::{ComponentHandle as _, Model as _};
        use std::rc::Rc;
        struct Headless(Rc<MinimalSoftwareWindow>);
        impl slint::platform::Platform for Headless {
            fn create_window_adapter(
                &self,
            ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Headless(window))).unwrap();
        let app = crate::AppWindow::new().unwrap();
        install(&app);
        let catalog = app.global::<crate::EmojiCatalog>();
        let groups = catalog.get_groups();
        assert_eq!(groups.row_count(), GROUPS.len());
        assert_eq!(
            groups
                .row_data(0)
                .unwrap()
                .entries
                .row_data(0)
                .unwrap()
                .glyph,
            "😀"
        );
        let found = catalog.invoke_search("rolling".into());
        let glyphs: Vec<_> = found.iter().map(|entry| entry.glyph).collect();
        assert_eq!(glyphs, ["🤣", "🙄"]);
    }
}
