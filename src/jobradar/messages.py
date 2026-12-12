"""Texts the backend sends to the user, in English, French and German.

`tr(lang, key, **values)` falls back to English for an unknown language.
The cover letter itself stays German (the job board is German); only the
labels around it follow the interface language.
"""
from __future__ import annotations

LANGS = ("en", "fr", "de")

M: dict[str, tuple[str, str, str]] = {
    "cv_too_large": ("the file is larger than 5 MB", "le fichier dépasse 5 Mo", "die Datei ist größer als 5 MB"),
    "cv_empty": ("the file is empty", "le fichier est vide", "die Datei ist leer"),
    "cv_decode": ("cannot decode the text file", "impossible de décoder le fichier texte", "die Textdatei kann nicht gelesen werden"),
    "cv_nopypdf": (
        "reading PDFs needs the 'pypdf' package (pip install pypdf); or paste the text of your CV into the box",
        "lire un PDF demande le paquet 'pypdf' (pip install pypdf) ; ou colle le texte de ton CV dans la zone",
        "zum Lesen von PDFs wird 'pypdf' benötigt (pip install pypdf); oder füge den Text deines Lebenslaufs ein",
    ),
    "cv_badpdf": ("cannot read this PDF ({err}); paste the text instead", "ce PDF est illisible ({err}) ; colle le texte à la place", "dieses PDF ist nicht lesbar ({err}); füge stattdessen den Text ein"),
    "cv_notext": ("this PDF has no text layer (a scan?); paste the text instead", "ce PDF n'a pas de texte (un scan ?) ; colle le texte à la place", "dieses PDF enthält keinen Text (ein Scan?); füge den Text ein"),
    "cv_type": ("use a .pdf, .txt or .md file, or paste the text", "utilise un fichier .pdf, .txt ou .md, ou colle le texte", "nutze eine .pdf-, .txt- oder .md-Datei oder füge den Text ein"),
    "s_cv_short": ("the CV text is empty or too short: upload your CV or paste its text", "le texte du CV est vide ou trop court : envoie ton CV ou colle son texte", "der Lebenslauf-Text ist leer oder zu kurz: lade ihn hoch oder füge ihn ein"),
    "s_desc_short": ("describe what you are looking for in a few words", "décris en quelques mots ce que tu cherches", "beschreibe in wenigen Worten, was du suchst"),
    "s_too_long": ("text too long", "texte trop long", "Text zu lang"),
    "s_unknown_session": ("unknown session: start again from the first page", "session inconnue : recommence depuis la première page", "unbekannte Sitzung: beginne auf der ersten Seite neu"),
    "s_no_posting": ("no posting with id {pid} in this session", "aucune offre {pid} dans cette session", "keine Stelle {pid} in dieser Sitzung"),
    "s_paste_short": ("paste the whole description of the posting (it looks too short)", "colle toute la description de l'offre (elle semble trop courte)", "füge die ganze Stellenbeschreibung ein (sie wirkt zu kurz)"),
    "s_paste_first": ("paste the description of the posting first", "colle d'abord la description de l'offre", "füge zuerst die Stellenbeschreibung ein"),
    "n_offline": (
        "The live job search is not reachable ({err}). Showing the local example postings instead.",
        "La recherche en direct est inaccessible ({err}). Affichage des offres d'exemple locales.",
        "Die Live-Suche ist nicht erreichbar ({err}). Es werden lokale Beispielstellen angezeigt.",
    ),
    "s_cv_confirm_short": ("the CV text is too short: keep the full text", "le texte du CV est trop court : garde le texte complet", "der Lebenslauf-Text ist zu kurz: behalte den vollständigen Text"),
    "n_none": ("The search found no posting for these words. Try describing the role differently.", "La recherche n'a trouvé aucune offre pour ces mots. Essaie de décrire le poste autrement.", "Die Suche fand keine Stelle zu diesen Wörtern. Beschreibe die Rolle anders."),
    "sec_experience": ("experience", "expérience", "Erfahrung"),
    "sec_education": ("education", "formation", "Ausbildung"),
    "sec_skills": ("skills", "compétences", "Kenntnisse"),
    "chk_section": ("Section: {name}", "Section : {name}", "Abschnitt: {name}"),
    "tip_section": (
        "Add a clearly titled '{name}' section; an ATS reads titles to sort your data.",
        "Ajoute une section « {name} » avec un titre clair ; un ATS lit les titres pour classer tes données.",
        "Füge einen klar betitelten Abschnitt „{name}“ hinzu; ein ATS sortiert deine Daten nach Überschriften.",
    ),
    "chk_email": ("E-mail address", "Adresse e-mail", "E-Mail-Adresse"),
    "tip_email": ("Write your e-mail address as plain text at the top.", "Écris ton adresse e-mail en texte simple, en haut.", "Schreibe deine E-Mail-Adresse als normalen Text oben hin."),
    "chk_phone": ("Phone number", "Numéro de téléphone", "Telefonnummer"),
    "tip_phone": ("Add a phone number as plain text.", "Ajoute un numéro de téléphone en texte simple.", "Füge eine Telefonnummer als normalen Text hinzu."),
    "chk_length": ("Length ({n} words)", "Longueur ({n} mots)", "Länge ({n} Wörter)"),
    "tip_short": ("Very short: add concrete projects and tools.", "Très court : ajoute des projets et des outils concrets.", "Sehr kurz: ergänze konkrete Projekte und Werkzeuge."),
    "tip_long": ("Long: keep one page, cut the oldest or least relevant lines.", "Long : garde une page, retire les lignes les plus anciennes ou les moins utiles.", "Lang: halte eine Seite ein, streiche die ältesten oder unwichtigsten Zeilen."),
    "chk_plain": ("Plain text readable", "Texte lisible", "Text lesbar"),
    "tip_plain": ("Almost no text was read: avoid images, text boxes and scanned PDFs.", "Presque aucun texte lu : évite les images, zones de texte et PDF scannés.", "Fast kein Text erkannt: vermeide Bilder, Textfelder und gescannte PDFs."),
    "tip_add": (
        "You told us you know {x}, and the posting asks for it, but your CV does not say it. Write it in your skills section and in one project line.",
        "Tu as dit connaître {x} et l'offre le demande, mais ton CV ne le dit pas. Écris-le dans tes compétences et dans une ligne de projet.",
        "Du hast gesagt, dass du {x} kannst, und die Stelle verlangt es, aber dein Lebenslauf nennt es nicht. Schreibe es in die Kenntnisse und in eine Projektzeile.",
    ),
    "tip_gaps": (
        "Not on your CV and not in your profile: {x}. Only add these if they are true; otherwise mention you are learning them.",
        "Ni sur ton CV ni dans ton profil : {x}. Ne les ajoute que si c'est vrai ; sinon dis que tu les apprends.",
        "Weder im Lebenslauf noch im Profil: {x}. Nur ergänzen, wenn es stimmt; sonst erwähne, dass du es lernst.",
    ),
    "tip_other": (
        "Words the posting repeats that your CV lacks: {x}. Use them where they describe real work.",
        "Mots répétés par l'offre et absents de ton CV : {x}. Utilise-les là où ils décrivent un vrai travail.",
        "Wörter, die die Stelle wiederholt und dein Lebenslauf nicht hat: {x}. Nutze sie, wo sie echte Arbeit beschreiben.",
    ),
    "tip_spelling": (
        "Use the same spelling as the posting (for example 'Machine Learning', not 'ML' only): an ATS matches words.",
        "Utilise la même orthographe que l'offre (par exemple « Machine Learning », pas seulement « ML ») : un ATS compare les mots.",
        "Nutze dieselbe Schreibweise wie die Stelle (zum Beispiel „Machine Learning“, nicht nur „ML“): ein ATS vergleicht Wörter.",
    ),
    "tip_pdf": (
        "Save as a text-based PDF, one column, standard headings, no tables or icons for skills.",
        "Enregistre en PDF texte, une colonne, titres standards, sans tableaux ni icônes pour les compétences.",
        "Speichere als Text-PDF, eine Spalte, Standardüberschriften, keine Tabellen oder Symbole für Kenntnisse.",
    ),
    "f_sender": ("Your name", "Ton nom", "Dein Name"),
    "h_sender": ("As on your CV.", "Comme sur ton CV.", "Wie im Lebenslauf."),
    "f_recipient": ("Greeting", "Formule d'appel", "Anrede"),
    "h_recipient": ("For example: Sehr geehrte Frau Müller, or: Sehr geehrte Damen und Herren,", "Par exemple : Sehr geehrte Frau Müller, ou : Sehr geehrte Damen und Herren,", "Zum Beispiel: Sehr geehrte Frau Müller, – oder: Sehr geehrte Damen und Herren,"),
    "f_motivation": ("Why this job and this company?", "Pourquoi ce poste et cette entreprise ?", "Warum diese Stelle und dieses Unternehmen?"),
    "h_motivation": ("Two or three sentences that only fit this company. Write them in German.", "Deux ou trois phrases qui ne vont qu'à cette entreprise. Écris-les en allemand.", "Zwei bis drei Sätze, die nur auf diese Firma passen."),
    "f_proof": ("Which project or experience proves you fit?", "Quel projet ou quelle expérience prouve que tu conviens ?", "Welches Projekt oder welche Erfahrung belegt deine Eignung?"),
    "h_proof": ("One concrete project with tools and result, in German.", "Un projet concret avec outils et résultat, en allemand.", "Ein konkretes Projekt mit Werkzeugen und Ergebnis."),
    "f_skills": ("Relevant skills", "Compétences pertinentes", "Passende Kenntnisse"),
    "h_skills": ("Only things you really can do.", "Seulement ce que tu sais vraiment faire.", "Nur Dinge, die du wirklich kannst."),
    "f_availability": ("Availability", "Disponibilité", "Verfügbarkeit"),
    "h_availability": ("Hours per week and start date, in German.", "Heures par semaine et date de début, en allemand.", "Stunden pro Woche und Starttermin."),
    "f_extra": ("Anything else? (optional)", "Autre chose ? (facultatif)", "Noch etwas? (optional)"),
    "h_extra": ("For example study place, moving, languages.", "Par exemple lieu d'études, déménagement, langues.", "Zum Beispiel Studienort, Umzug, Sprachen."),
}


def tr(lang: str, key: str, **values: object) -> str:
    variants = M[key]
    text = variants[LANGS.index(lang)] if lang in LANGS else variants[0]
    return text.format(**values) if values else text
