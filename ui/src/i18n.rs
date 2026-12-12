//! Interface texts in English, French and German, and the country list.
//!
//! English is the default. Choosing a country selects the language spoken
//! there; the language links under it switch language directly. The choice is
//! kept in two cookies (`lang`, `country`). A text may contain `{}`, which the
//! caller replaces (see `fill`).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Fr,
    De,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::De => "de",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        match code {
            "en" => Some(Lang::En),
            "fr" => Some(Lang::Fr),
            "de" => Some(Lang::De),
            _ => None,
        }
    }

    fn index(self) -> usize {
        match self {
            Lang::En => 0,
            Lang::Fr => 1,
            Lang::De => 2,
        }
    }
}

/// What the page needs to know about the visitor.
pub struct Ui {
    pub lang: Lang,
    pub country: String,
}

impl Ui {
    pub fn default_ui() -> Ui {
        Ui {
            lang: Lang::En,
            country: String::new(),
        }
    }
}

/// (code, name shown, language spoken there)
pub const COUNTRIES: &[(&str, &str, Lang)] = &[
    ("DE", "Deutschland", Lang::De),
    ("AT", "Österreich", Lang::De),
    ("CH", "Schweiz / Suisse", Lang::De),
    ("FR", "France", Lang::Fr),
    ("BE", "België / Belgique", Lang::Fr),
    ("LU", "Luxembourg", Lang::Fr),
    ("CM", "Cameroun", Lang::Fr),
    ("CI", "Côte d'Ivoire", Lang::Fr),
    ("SN", "Sénégal", Lang::Fr),
    ("GB", "United Kingdom", Lang::En),
    ("IE", "Ireland", Lang::En),
    ("US", "United States", Lang::En),
    ("CA", "Canada", Lang::En),
    ("XX", "Other / Autre / Andere", Lang::En),
];

pub fn country_lang(code: &str) -> Option<Lang> {
    COUNTRIES.iter().find(|(c, _, _)| *c == code).map(|(_, _, l)| *l)
}

/// Replaces the first `{}` in a text.
pub fn fill(text: &str, value: &str) -> String {
    text.replacen("{}", value, 1)
}

pub fn t(lang: Lang, key: &str) -> &'static str {
    TABLE
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v[lang.index()])
        .unwrap_or("?")
}

pub const TABLE: &[(&str, [&str; 3])] = &[
    ("nav_profile", ["Profile", "Profil", "Profil"]),
    ("nav_radar", ["Radar", "Radar", "Radar"]),
    ("nav_ranking", ["Ranking", "Classement", "Rangliste"]),
    ("nav_cv", ["CV and ATS", "CV et ATS", "Lebenslauf und ATS"]),
    ("nav_letter", ["Cover letter", "Lettre de motivation", "Anschreiben"]),
    ("new_search", ["New search", "Nouvelle recherche", "Neue Suche"]),
    ("privacy", [
        "Your CV stays on this computer. Only short search words go to the job board. Nothing is sent to an employer.",
        "Ton CV reste sur cet ordinateur. Seuls quelques mots de recherche vont au job board. Rien n'est envoyé à un employeur.",
        "Dein Lebenslauf bleibt auf diesem Computer. Nur kurze Suchwörter gehen an das Jobportal. Nichts wird an Arbeitgeber gesendet.",
    ]),
    ("country", ["Country", "Pays", "Land"]),
    ("language", ["Language", "Langue", "Sprache"]),
    ("step", ["Step {}", "Étape {}", "Schritt {}"]),
    ("ob_title", ["Let's find your next job", "Trouvons ton prochain emploi", "Finden wir deinen nächsten Job"]),
    ("ob_lead", [
        "Upload your CV and tell us what you are looking for. JobRadar searches the job board, then ranks the results for you.",
        "Envoie ton CV et dis-nous ce que tu cherches. JobRadar cherche sur le job board, puis classe les résultats pour toi.",
        "Lade deinen Lebenslauf hoch und sag uns, was du suchst. JobRadar durchsucht das Jobportal und rankt die Ergebnisse.",
    ]),
    ("ob_cv", ["Your CV", "Ton CV", "Dein Lebenslauf"]),
    ("ob_drop", ["Upload your CV", "Envoie ton CV", "Lebenslauf hochladen"]),
    ("ob_drop_hint", [
        "PDF, TXT or MD, up to 5 MB. You can also drop the file here.",
        "PDF, TXT ou MD, 5 Mo max. Tu peux aussi déposer le fichier ici.",
        "PDF, TXT oder MD, bis 5 MB. Du kannst die Datei auch hier ablegen.",
    ]),
    ("ob_paste", ["...or paste the text of your CV", "...ou colle le texte de ton CV", "...oder füge den Text deines Lebenslaufs ein"]),
    ("ob_desc", ["About you and what you want", "À propos de toi et de ce que tu veux", "Über dich und was du suchst"]),
    ("ob_desc_ph", [
        "What do you study or do? Which job do you want? Where, how many hours, remote or on site?",
        "Que fais-tu ou étudies-tu ? Quel poste veux-tu ? Où, combien d'heures, à distance ou sur place ?",
        "Was studierst oder machst du? Welche Stelle willst du? Wo, wie viele Stunden, remote oder vor Ort?",
    ]),
    ("ob_examples", ["Examples:", "Exemples :", "Beispiele:"]),
    ("ob_ex1", [
        "Working student in AI and LLMs, 20 hours a week, near Kassel, Python and RAG.",
        "Étudiant salarié en IA et LLM, 20 heures par semaine, près de Kassel, Python et RAG.",
        "Werkstudent im Bereich KI und LLM, 20 Stunden pro Woche, bei Kassel, Python und RAG.",
    ]),
    ("ob_ex2", [
        "Internship in data engineering, remote is fine, Python and SQL.",
        "Stage en data engineering, télétravail possible, Python et SQL.",
        "Praktikum im Data Engineering, remote ist in Ordnung, Python und SQL.",
    ]),
    ("ob_ex3", [
        "Junior software developer, full time, Berlin or remote.",
        "Développeur logiciel junior, temps plein, Berlin ou à distance.",
        "Junior Softwareentwickler, Vollzeit, Berlin oder remote.",
    ]),
    ("ob_go", ["Find jobs", "Chercher des offres", "Stellen suchen"]),
    ("ob_busy", ["Searching the job board...", "Recherche sur le job board...", "Suche im Jobportal..."]),
    ("ob_review", [
        "You can check the CV text before you start.",
        "Tu peux vérifier le texte du CV avant de lancer.",
        "Du kannst den Lebenslauf-Text vor dem Start prüfen.",
    ]),
    ("js_reading", ["Reading {f} ...", "Lecture de {f} ...", "{f} wird gelesen ..."]),
    ("js_done", [
        "Read {n} characters from {f}. Check the text below.",
        "{n} caractères lus dans {f}. Vérifie le texte ci-dessous.",
        "{n} Zeichen aus {f} gelesen. Prüfe den Text unten.",
    ]),
    ("js_big", ["This file is larger than 5 MB.", "Ce fichier dépasse 5 Mo.", "Diese Datei ist größer als 5 MB."]),
    ("js_net", ["JobRadar could not be reached.", "JobRadar est injoignable.", "JobRadar ist nicht erreichbar."]),
    ("copied", ["Copied", "Copié", "Kopiert"]),
    ("rd_found", ["{} postings found", "{} offres trouvées", "{} Stellen gefunden"]),
    ("rd_live", ["Live job board", "Job board en direct", "Live-Jobportal"]),
    ("rd_local", ["Local examples", "Exemples locaux", "Lokale Beispiele"]),
    ("rd_searched", ["Searched for:", "Recherché :", "Gesucht:"]),
    ("rd_understood", ["What I understood", "Ce que j'ai compris", "Was ich verstanden habe"]),
    ("rd_near", ["near {}", "près de {}", "bei {}"]),
    ("rd_hours", ["{} h/week", "{} h/semaine", "{} Std./Woche"]),
    ("rd_remote", ["remote ok", "télétravail ok", "Remote möglich"]),
    ("rd_onsite", ["on site", "sur place", "vor Ort"]),
    ("rd_noskill", [
        "No technical skill was recognised. Add tool names to your description for better results.",
        "Aucune compétence technique reconnue. Ajoute des noms d'outils à ta description pour de meilleurs résultats.",
        "Keine technische Kompetenz erkannt. Nenne Werkzeuge in deiner Beschreibung für bessere Ergebnisse.",
    ]),
    ("rd_skills", ["Skills found in your CV and text:", "Compétences trouvées dans ton CV et ton texte :", "Gefundene Kenntnisse in Lebenslauf und Text:"]),
    ("rd_ask_h", [
        "Check how well they match your profile?",
        "Vérifier leur compatibilité avec ton profil ?",
        "Passung mit deinem Profil prüfen?",
    ]),
    ("rd_ask_p", [
        "I compare each posting with your CV and your wishes and rank them from most to least compatible.",
        "Je compare chaque offre à ton CV et à tes souhaits et je les classe de la plus à la moins compatible.",
        "Ich vergleiche jede Stelle mit deinem Lebenslauf und deinen Wünschen und sortiere von am besten bis am wenigsten passend.",
    ]),
    ("rd_yes", ["Yes, rank them", "Oui, classe-les", "Ja, bitte ranken"]),
    ("rd_no", ["Just show the list", "Afficher seulement la liste", "Nur die Liste zeigen"]),
    ("rd_all", ["All postings found", "Toutes les offres trouvées", "Alle gefundenen Stellen"]),
    ("rd_home", ["home office possible", "télétravail possible", "Homeoffice möglich"]),
    ("rd_open", ["Open", "Ouvrir", "Öffnen"]),
    ("rd_none_h", ["Nothing found", "Rien trouvé", "Nichts gefunden"]),
    ("rd_none_p", [
        "Try again with other words: a job title, a tool, a city.",
        "Réessaie avec d'autres mots : un intitulé de poste, un outil, une ville.",
        "Versuche es mit anderen Wörtern: einer Berufsbezeichnung, einem Werkzeug, einer Stadt.",
    ]),
    ("rd_change", ["Change my description", "Modifier ma description", "Beschreibung ändern"]),
    ("rk_title", ["Ranking by compatibility", "Classement par compatibilité", "Rangliste nach Passung"]),
    ("rk_lead", [
        "Stars show how well a posting fits you: the skills it asks for, and how close its text is to your CV and wishes. Skills you have are green, missing ones are dashed. It is a guide, not a verdict.",
        "Les étoiles montrent à quel point une offre te correspond : les compétences demandées et la proximité de son texte avec ton CV et tes souhaits. Les compétences que tu as sont en vert, celles qui manquent en pointillés. C'est un guide, pas un verdict.",
        "Die Sterne zeigen, wie gut eine Stelle zu dir passt: die verlangten Kenntnisse und wie nah ihr Text an Lebenslauf und Wünschen ist. Vorhandene Kenntnisse sind grün, fehlende gestrichelt. Ein Anhaltspunkt, kein Urteil.",
    ]),
    ("rk_hidden", [
        "{} posting(s) look unrelated to a technical role and are hidden.",
        "{} offre(s) semblent sans rapport avec un poste technique et sont masquées.",
        "{} Stelle(n) wirken nicht technisch und sind ausgeblendet.",
    ]),
    ("rk_show", ["Show them", "Les afficher", "Anzeigen"]),
    ("rk_hide", ["Hide weak fits", "Masquer les faibles", "Schwache ausblenden"]),
    ("rk_empty", ["No posting to rank.", "Aucune offre à classer.", "Keine Stelle zum Ranken."]),
    ("rk_improve", ["Improve my CV", "Améliorer mon CV", "Lebenslauf verbessern"]),
    ("rk_saved", ["description saved", "description enregistrée", "Beschreibung gespeichert"]),
    ("rk_next", [
        "Next: pick a posting, paste its description, and JobRadar shows how to adapt your CV for an applicant-tracking system.",
        "Ensuite : choisis une offre, colle sa description, et JobRadar montre comment adapter ton CV pour un système de suivi des candidatures (ATS).",
        "Als Nächstes: wähle eine Stelle, füge ihre Beschreibung ein, und JobRadar zeigt, wie du den Lebenslauf für ein Bewerbermanagementsystem (ATS) anpasst.",
    ]),
    ("v_good", ["Good fit", "Bonne adéquation", "Gute Passung"]),
    ("v_maybe", ["Check details", "À vérifier", "Details prüfen"]),
    ("v_poor", ["Weak fit", "Faible adéquation", "Geringe Passung"]),
    ("stars", ["{} out of 5", "{} sur 5", "{} von 5"]),
    ("jb_open", ["Open the posting", "Ouvrir l'offre", "Stelle öffnen"]),
    ("jb_h", ["Paste the posting description", "Colle la description de l'offre", "Stellenbeschreibung einfügen"]),
    ("jb_s1", ["Open the posting with the button above.", "Ouvre l'offre avec le bouton ci-dessus.", "Öffne die Stelle mit dem Button oben."]),
    ("jb_s2", ["Select the whole description and copy it.", "Sélectionne toute la description et copie-la.", "Markiere die ganze Beschreibung und kopiere sie."]),
    ("jb_s3", [
        "Paste it below. JobRadar compares it with your CV.",
        "Colle-la ci-dessous. JobRadar la compare à ton CV.",
        "Füge sie unten ein. JobRadar vergleicht sie mit deinem Lebenslauf.",
    ]),
    ("jb_label", ["Posting description", "Description de l'offre", "Stellenbeschreibung"]),
    ("jb_ph", ["Paste the posting here", "Colle l'offre ici", "Stelle hier einfügen"]),
    ("jb_go", ["Analyse my CV", "Analyser mon CV", "Lebenslauf analysieren"]),
    ("jb_busy", ["Comparing your CV with the posting...", "Comparaison de ton CV avec l'offre...", "Vergleiche Lebenslauf und Stelle..."]),
    ("jb_saved", ["Description saved.", "Description enregistrée.", "Beschreibung gespeichert."]),
    ("jb_see", ["See the CV analysis", "Voir l'analyse du CV", "Analyse ansehen"]),
    ("jb_or", ["or", "ou", "oder"]),
    ("jb_write", ["write the letter", "écrire la lettre", "Anschreiben schreiben"]),
    ("jb_again", ["Paste again below to replace it.", "Colle à nouveau ci-dessous pour la remplacer.", "Füge unten erneut ein, um sie zu ersetzen."]),
    ("at_title", ["Your CV against {}", "Ton CV face à {}", "Dein Lebenslauf für {}"]),
    ("at_score_h", ["Keyword match", "Correspondance des mots-clés", "Schlüsselwort-Treffer"]),
    ("at_score_p", [
        "Share of the posting's important words that your CV already contains.",
        "Part des mots importants de l'offre que ton CV contient déjà.",
        "Anteil der wichtigen Wörter der Stelle, die dein Lebenslauf schon enthält.",
    ]),
    ("at_ready", ["Ready to read?", "Lisible par un ATS ?", "Für ATS lesbar?"]),
    ("at_found", ["Already on your CV", "Déjà sur ton CV", "Schon im Lebenslauf"]),
    ("at_add", [
        "You said you have these, but the CV does not show them: add them",
        "Tu dis les avoir, mais le CV ne les montre pas : ajoute-les",
        "Du sagst, du hast sie, aber der Lebenslauf zeigt sie nicht: ergänze sie",
    ]),
    ("at_gaps", [
        "Asked by the posting, not on your CV or in your profile",
        "Demandé par l'offre, absent de ton CV et de ton profil",
        "Von der Stelle verlangt, nicht im Lebenslauf oder Profil",
    ]),
    ("at_other", ["Other words the posting repeats", "Autres mots répétés par l'offre", "Weitere Wörter, die die Stelle wiederholt"]),
    ("at_change", ["What to change", "Quoi modifier", "Was du ändern solltest"]),
    ("at_summary", ["A summary line you can adapt", "Une ligne de résumé à adapter", "Eine Zusammenfassung zum Anpassen"]),
    ("at_summary_p", [
        "Built only from skills already on your CV. Rewrite it in your own words.",
        "Construite seulement avec des compétences déjà sur ton CV. Réécris-la avec tes mots.",
        "Nur aus Kenntnissen gebaut, die schon im Lebenslauf stehen. Formuliere sie in eigenen Worten um.",
    ]),
    ("at_copy", ["Copy", "Copier", "Kopieren"]),
    ("at_letter", ["Write the cover letter", "Écrire la lettre de motivation", "Anschreiben schreiben"]),
    ("at_another", ["Paste another description", "Coller une autre description", "Andere Beschreibung einfügen"]),
    ("at_rewrite", ["Rewrite my CV for this job", "Réécrire mon CV pour cette offre", "Lebenslauf für diese Stelle neu schreiben"]),
    ("rw_title", ["Rewrite your CV for {}", "Réécris ton CV pour {}", "Schreibe deinen Lebenslauf für {} neu"]),
    ("rw_p", ["JobRadar builds a clean version with standard headings that an applicant tracking system reads well. It copies your own text and never invents anything. Tell us first which missing requirements you really have.", "JobRadar construit une version propre, avec des titres standards que les systèmes ATS lisent bien. Il copie ton propre texte et n'invente rien. Dis d'abord lesquelles des exigences manquantes tu possèdes vraiment.", "JobRadar baut eine saubere Fassung mit Standardüberschriften, die ATS-Systeme gut lesen. Dein eigener Text wird übernommen, nichts wird erfunden. Sage zuerst, welche fehlenden Anforderungen du wirklich erfüllst."]),
    ("rw_before", ["Match with your current CV: {} %", "Correspondance avec ton CV actuel : {} %", "Passung mit deinem aktuellen Lebenslauf: {} %"]),
    ("rw_ask_h", ["Requirements missing from your CV", "Exigences absentes de ton CV", "Anforderungen, die in deinem Lebenslauf fehlen"]),
    ("rw_ask_p", ["Tick each skill you really have. Ticked skills go into the new CV, the others are skipped.", "Coche chaque compétence que tu as vraiment. Les cochées entrent dans le nouveau CV, les autres sont ignorées.", "Hake jede Kenntnis an, die du wirklich hast. Angehakte kommen in den neuen Lebenslauf, die anderen werden übersprungen."]),
    ("rw_ask_none", ["No requirement is missing, so there is nothing to ask.", "Aucune exigence ne manque, rien à demander.", "Keine Anforderung fehlt, es gibt nichts zu fragen."]),
    ("rw_auto_h", ["Added because you already named them", "Ajoutées car tu les as déjà citées", "Ergänzt, weil du sie schon genannt hast"]),
    ("rw_name", ["Your name on the CV", "Ton nom sur le CV", "Dein Name im Lebenslauf"]),
    ("rw_go", ["Rewrite my CV", "Réécrire mon CV", "Lebenslauf neu schreiben"]),
    ("rw_draft_title", ["Check your new CV for {}", "Vérifie ton nouveau CV pour {}", "Prüfe deinen neuen Lebenslauf für {}"]),
    ("rw_draft_p", ["Read every line and correct anything wrong right in the box. Nothing leaves this page.", "Lis chaque ligne et corrige directement dans la boîte ce qui est faux. Rien ne quitte cette page.", "Lies jede Zeile und korrigiere Falsches direkt im Feld. Nichts verlässt diese Seite."]),
    ("rw_after", ["Match with the new CV: {} %", "Correspondance avec le nouveau CV : {} %", "Passung mit dem neuen Lebenslauf: {} %"]),
    ("rw_added", ["Added to the CV", "Ajoutées au CV", "Im Lebenslauf ergänzt"]),
    ("rw_skipped", ["Skipped, not added", "Ignorées, non ajoutées", "Übersprungen, nicht ergänzt"]),
    ("rw_ok", ["It is correct, continue", "C'est correct, continuer", "Stimmt so, weiter"]),
    ("rw_again", ["Change my answers", "Modifier mes réponses", "Antworten ändern"]),
    ("rw_ready", ["Match {} %: you can apply.", "Correspondance {} % : tu peux postuler.", "Passung {} %: du kannst dich bewerben."]),
    ("rw_low", ["Match {} % is below the 90 % you set. Applying is not recommended.", "La correspondance {} % est sous les 90 % que tu as fixés. Postuler n'est pas recommandé.", "Die Passung {} % liegt unter den 90 %, die du festgelegt hast. Eine Bewerbung wird nicht empfohlen."]),
    ("rw_missing", ["Still missing", "Toujours absentes", "Weiterhin offen"]),
    ("lt_drafted", ["The fields are drafted from your verified CV. Change anything you like.", "Les champs sont pré-remplis depuis ton CV vérifié. Modifie ce que tu veux.", "Die Felder sind aus deinem geprüften Lebenslauf vorbereitet. Ändere, was du willst."]),
    ("lt_title", ["Cover letter for {}", "Lettre de motivation pour {}", "Anschreiben für {}"]),
    ("lt_ph_h", ["Your letter appears here", "Ta lettre apparaît ici", "Dein Anschreiben erscheint hier"]),
    ("lt_ph_p", [
        "Fill in the fields and press the button. JobRadar writes only the frame: every claim about you comes from your own words. The letter is written in German, like the postings.",
        "Remplis les champs et appuie sur le bouton. JobRadar n'écrit que le cadre : tout ce qui parle de toi vient de tes mots. La lettre est en allemand, comme les offres.",
        "Fülle die Felder aus und drücke den Button. JobRadar schreibt nur den Rahmen: alles über dich stammt aus deinen Worten. Das Anschreiben ist auf Deutsch.",
    ]),
    ("lt_go", ["Write my letter", "Écrire ma lettre", "Anschreiben erstellen"]),
    ("lt_back", ["CV analysis", "Analyse du CV", "CV-Analyse"]),
    ("lt_missing", [
        "Still empty: {}. The letter is shorter without them.",
        "Encore vide : {}. La lettre est plus courte sans eux.",
        "Noch leer: {}. Ohne sie ist das Anschreiben kürzer.",
    ]),
    ("lt_subject", ["Subject", "Objet", "Betreff"]),
    ("lt_letter", ["Letter", "Lettre", "Anschreiben"]),
    ("lt_copy", ["Copy the letter", "Copier la lettre", "Anschreiben kopieren"]),
    ("lt_dl", ["Download .txt", "Télécharger en .txt", ".txt herunterladen"]),
    ("lt_nosend", [
        "JobRadar does not send anything. Copy the letter into your own e-mail or application form.",
        "JobRadar n'envoie rien. Copie la lettre dans ton e-mail ou ton formulaire de candidature.",
        "JobRadar sendet nichts. Kopiere das Anschreiben in deine E-Mail oder dein Bewerbungsformular.",
    ]),
    ("lp_h1a", ["Find your next job", "Trouve ton prochain emploi", "Finde deinen nächsten Job"]),
    ("lp_h1b", ["in your own words", "avec tes propres mots", "in deinen eigenen Worten"]),
    ("lp_sub", [
        "One tool for your search: describe what you want, see offers ranked by fit, adapt your CV for applicant-tracking systems and write your cover letter.",
        "Un seul outil pour ta recherche : décris ce que tu veux, vois les offres classées par adéquation, adapte ton CV aux systèmes de suivi des candidatures et écris ta lettre de motivation.",
        "Ein Werkzeug für deine Suche: beschreibe, was du willst, sieh die Stellen nach Passung sortiert, passe deinen Lebenslauf für ATS an und schreibe dein Anschreiben.",
    ]),
    ("lp_cta", ["Get started", "Commencer", "Los geht's"]),
    ("lp_tools", ["Tools", "Outils", "Werkzeuge"]),
    ("lp_t1", ["CV and ATS check", "Analyse du CV et ATS", "Lebenslauf- und ATS-Check"]),
    ("lp_t1p", [
        "See which keywords of a posting your CV contains, and what to change.",
        "Vois quels mots-clés d'une offre ton CV contient, et quoi modifier.",
        "Sieh, welche Schlüsselwörter einer Stelle dein Lebenslauf enthält und was du ändern solltest.",
    ]),
    ("lp_t1l", ["Check my CV", "Analyser mon CV", "Lebenslauf prüfen"]),
    ("lp_t2p", [
        "Write a cover letter from your own words, with fields to fill in.",
        "Écris une lettre de motivation avec tes propres mots, à partir de champs à remplir.",
        "Schreibe ein Anschreiben aus deinen eigenen Worten, mit Feldern zum Ausfüllen.",
    ]),
    ("lp_t2l", ["Write a letter", "Écrire une lettre", "Anschreiben schreiben"]),
    ("lp_jobs", ["Jobs", "Offres", "Stellen"]),
    ("lp_jobsp", [
        "Search the German job board from a short description of what you want.",
        "Cherche sur le job board allemand à partir d'une courte description de ce que tu veux.",
        "Durchsuche das deutsche Jobportal mit einer kurzen Beschreibung deiner Wünsche.",
    ]),
    ("lp_rankp", [
        "Offers ordered from most to least compatible, shown with stars.",
        "Les offres classées de la plus à la moins compatible, avec des étoiles.",
        "Stellen von am besten bis am wenigsten passend sortiert, mit Sternen.",
    ]),
    ("lp_rankl", ["Rank my offers", "Classer mes offres", "Meine Stellen ranken"]),
    ("lp_example", ["Example, not real postings", "Exemple, pas de vraies offres", "Beispiel, keine echten Stellen"]),
    ("lp_how", ["How it works", "Comment ça marche", "So funktioniert es"]),
    ("lp_s1", ["Tell us who you are", "Dis-nous qui tu es", "Sag uns, wer du bist"]),
    ("lp_s1p", [
        "Upload your CV and write a few lines about your needs.",
        "Envoie ton CV et écris quelques lignes sur tes besoins.",
        "Lade deinen Lebenslauf hoch und schreibe ein paar Zeilen zu deinen Wünschen.",
    ]),
    ("lp_s2", ["We search", "On cherche", "Wir suchen"]),
    ("lp_s2p", [
        "JobRadar searches the job board from your words.",
        "JobRadar cherche sur le job board à partir de tes mots.",
        "JobRadar durchsucht das Jobportal mit deinen Worten.",
    ]),
    ("lp_s3", ["You compare", "Tu compares", "Du vergleichst"]),
    ("lp_s3p", [
        "Offers are ranked from most to least compatible.",
        "Les offres sont classées de la plus à la moins compatible.",
        "Die Stellen werden nach Passung sortiert.",
    ]),
    ("lp_s4", ["You apply better", "Tu postules mieux", "Du bewirbst dich besser"]),
    ("lp_s4p", [
        "Adapt your CV for ATS and write your cover letter.",
        "Adapte ton CV aux ATS et écris ta lettre de motivation.",
        "Passe deinen Lebenslauf für ATS an und schreibe dein Anschreiben.",
    ]),
    ("lp_banner", ["Get ahead of the competition", "Prends de l'avance sur la concurrence", "Verschaffe dir einen Vorsprung"]),
    ("lp_bannerp", [
        "Stand out with an application that fits the job.",
        "Démarque-toi avec une candidature adaptée au poste.",
        "Hebe dich mit einer passenden Bewerbung ab.",
    ]),
    ("ft_project", ["Project", "Projet", "Projekt"]),
    ("ft_built", ["Built by", "Créé par", "Entwickelt von"]),
    ("theme", ["Switch light or dark mode", "Changer entre mode clair et sombre", "Zwischen hellem und dunklem Modus wechseln"]),
    ("required", ["required", "obligatoire", "Pflichtfeld"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_exists_in_three_languages_with_the_same_holes() {
        let mut seen = std::collections::HashSet::new();
        for (key, variants) in TABLE {
            assert!(seen.insert(*key), "duplicate key {key}");
            for v in variants {
                assert!(!v.trim().is_empty(), "empty text for {key}");
            }
            let holes = |s: &str| s.matches("{}").count() + s.matches("{f}").count() * 10 + s.matches("{n}").count() * 100;
            assert_eq!(holes(variants[0]), holes(variants[1]), "{key} fr");
            assert_eq!(holes(variants[0]), holes(variants[2]), "{key} de");
        }
    }

    #[test]
    fn lookup_and_fill() {
        assert_eq!(t(Lang::Fr, "nav_ranking"), "Classement");
        assert_eq!(t(Lang::De, "nav_ranking"), "Rangliste");
        assert_eq!(t(Lang::En, "unknown key"), "?");
        assert_eq!(fill(t(Lang::En, "rd_found"), "12"), "12 postings found");
    }

    #[test]
    fn countries_select_their_language() {
        assert_eq!(country_lang("DE"), Some(Lang::De));
        assert_eq!(country_lang("FR"), Some(Lang::Fr));
        assert_eq!(country_lang("US"), Some(Lang::En));
        assert_eq!(country_lang("ZZ"), None);
        assert_eq!(Lang::from_code("fr"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("es"), None);
    }
}
