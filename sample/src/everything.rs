//! One page with every kind of line that there is: to see them all at once, in each system.

use exocommon::{Entry, Settings};

const FOLDER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M3 6h7l2 2h9v11H3z" fill="#5294e2"/><path d="M3 10h18v9H3z" fill="#6aaaf0"/></svg>"##;
const DISK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 4h13l3 3v13H4z" fill="#4f5561"/><path d="M8 4h8v5H8z" fill="#dfe3ea"/><path d="M7 12h10v8H7z" fill="#f5c451"/></svg>"##;
const PRINTER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M7 3h10v6H7z" fill="#dfe3ea"/><path d="M3 9h18v8H3z" fill="#7c8494"/><path d="M7 14h10v7H7z" fill="#8fd19e"/></svg>"##;
const ROCKET: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 2c4 3 5 8 4 13H8C7 10 8 5 12 2z" fill="#e0566b"/><circle cx="12" cy="9" r="2" fill="#fff"/><path d="M9 16h6l-3 6z" fill="#f5a623"/></svg>"##;

pub fn list(all: &mut Settings, l: usize) {
    let t = |texts: [&'static str; 3]| texts[l];
    let entry = |id: &str, name: &str, icon: &str| Entry { coloured: true, own: id == "own", ..Entry::new(id, name, icon) };
    let buttons = [entry("open", t(["Open", "Öffnen", "Megnyitás"]), FOLDER), entry("save", t(["Save", "Speichern", "Mentés"]), DISK), entry("print", t(["Print", "Drucken", "Nyomtatás"]), PRINTER), entry("own", t(["Own button", "Eigener Knopf", "Saját gomb"]), ROCKET)];
    let now = [("open", true), ("save", true), ("|", true), ("own", true), ("print", false)].map(|(id, on)| (id.to_owned(), on));

    let page = all.page("everything", t(["Everything", "Alles", "Minden elem"]), "layers").group();
    let page = page.banner("restart", t(["Counts after the next start.", "Gilt nach dem nächsten Start.", "A változás az újraindítás után érvényes."]), 3).buttons(&[t(["Restart", "Neu starten", "Újraindítás"])]);
    let page = page.banner("info", t(["Everything stays on this computer.", "Alles bleibt auf diesem Computer.", "Minden ezen a gépen marad."]), 0);

    let page = page.head(t(["Choices", "Auswahl", "Választás"])).buttons(&[t(["All as usual", "Alles wie üblich", "Minden alapra"])]);
    let page = page.switch("e-switch", t(["Switch", "Schalter", "Kapcsoló"]), t(["With an explanation.", "Mit Erklärung.", "Magyarázattal."]), true);
    let page = page.list("e-list", t(["List", "Liste", "Lista"]), "", &["Breeze", "Fusion", "Windows"], 0).pills("e-pills", t(["A few words", "Wenige Wörter", "Néhány szó"]), "", &["PNG", "JPEG", "WebP"], 1);
    let ways = [
        (t(["Only on this computer", "Nur auf diesem Computer", "Csak ezen a gépen"]), t(["Nothing leaves it.", "Nichts verlässt ihn.", "Semmi nem hagyja el."])),
        (t(["Also in my network", "Auch in meinem Netzwerk", "A saját hálózaton is"]), t(["For another computer with Ollama.", "Für einen anderen Computer mit Ollama.", "Például egy másik gépen futó Ollamához."])),
    ];
    let page = page.ways("e-ways", t(["How far may a picture go?", "Wie weit darf ein Bild gehen?", "Meddig mehet a kép?"]), "", &ways, 0);

    let page = page.head(t(["Values", "Werte", "Értékek"]));
    let page = page.number("e-number", t(["Font size", "Schriftgröße", "Betűméret"]), t(["The arrow is there because it was changed.", "Der Pfeil ist da, weil sie geändert wurde.", "A nyíl azért látszik, mert át van írva."]), 8..=30, 17).unit("px").usual(15);
    let page = page.pair("e-pair", t(["Size", "Größe", "Méret"]), "", 1..=9999, (800, 600)).unit("px").slider("e-slider", t(["Strength", "Stärke", "Erősség"]), "", 0..=100, 62).unit("%");
    let page = page.color("e-color", t(["Around the picture", "Rund um das Bild", "A kép körül"]), "", "#404040").keys("e-keys", t(["Screenshot", "Bildschirmfoto", "Képernyőkép"]), "", "Ctrl+Print");

    let page = page.head(t(["Texts", "Texte", "Szövegek"])).text("e-text", t(["Name", "Name", "Név"]), "", t(["Empty: as usual", "Leer: wie üblich", "Üresen: a szokásos"]), "");
    let page = page.text("e-secret", t(["Password", "Passwort", "Jelszó"]), "", "", "correct horse").secret().text("e-key", t(["API key", "API-Schlüssel", "API-kulcs"]), "", "", "sk-0123456789-4f2a").api_key();
    let page = page.text("e-stored", t(["API key in the keyring", "API-Schlüssel im Schlüsselbund", "API-kulcs a kulcstárban"]), t(["Write a new one to replace it.", "Schreiben Sie einen neuen, um ihn zu ersetzen.", "Ha újat írsz be, az lép a helyére."]), "", "").stored("9c1e").buttons(&[t(["Remove", "Entfernen", "Törlés"])]);
    let page = page.text("address", t(["Address of the server", "Adresse des Servers", "Kiszolgáló címe"]), "", "", "127.0.0.1;11434");
    let page = page.wrong(t(["That is no address. Like this: http://127.0.0.1:11434", "Das ist keine Adresse. So: http://127.0.0.1:11434", "Ez nem cím. Így írd: http://127.0.0.1:11434"]));
    let page = page.folder("e-folder", t(["Folder", "Ordner", "Mappa"]), "", "~/Pictures", "").text("e-command", t(["Only to copy", "Nur zum Kopieren", "Csak másolható"]), "", "", "sudo pacman -S yt-dlp").full().read_only();
    let page = page.folders("e-folders", t(["Several folders", "Mehrere Ordner", "Több mappa"]), "", &["/home/anna/Pictures", "/media/anna/Archive"]);
    let page = page.long_text("e-long", t(["Several lines", "Mehrere Zeilen", "Több sor"]), "", 2, t(["Answer shortly.", "Antworte kurz.", "Válaszolj röviden."]));

    let page = page.head(t(["Lists", "Listen", "Listák"]));
    let page = page.order("e-order", t(["Buttons of the toolbar", "Knöpfe der Werkzeugleiste", "Az eszköztár gombjai"]), t(["Drag them to another place.", "Ziehen Sie sie an eine andere Stelle.", "Húzással rendezhetők."]), &buttons, &now);
    let page = page.separators().buttons(&[t(["Add a button …", "Knopf hinzufügen …", "Gomb hozzáadása …"]), t(["As usual", "Wie üblich", "Eredeti eszköztár"])]);
    let rows = [["GIMP", "gimp", "png jpg"], ["Inkscape", "inkscape", "svg"]].map(|row| row.map(str::to_owned).to_vec());
    let columns = [t(["Name", "Name", "Név"]), t(["Command", "Befehl", "Parancs"]), t(["File types", "Dateitypen", "Fájltípusok"])];
    let page = page.table("e-table", t(["Table: programs", "Tabelle: Programme", "Táblázat: programok"]), "", &columns, &rows);
    let page = page.item("e-item", "words", t(["Plugin, model, server", "Plugin, Modell, Server", "Bővítmény, modell, szerver"]), t(["Loading: 41 of 63 MB", "Lädt: 41 von 63 MB", "Letöltés: 41 / 63 MB"]), Some(true));
    let page = page.badge("1.2.0", 0).buttons(&[t(["Stop", "Anhalten", "Leállítás"])]).menu(&[t(["Remove", "Entfernen", "Eltávolítás"])]).progress(65);
    let page = page.fold("e-fold", t(["Needed seldom", "Selten gebraucht", "Ritkán kell"]), t(["A click opens it.", "Ein Klick öffnet es.", "Kattintásra lenyílik."]));
    let page = page.switch("e-deep", t(["Something seldom", "Etwas Seltenes", "Valami ritka"]), "", false).fold_end();
    page.go("appearance", t(["Skins and colours", "Skins und Farben", "Skinek és színek"]), t(["Leads to another page.", "Führt zu einer anderen Seite.", "Másik lapra visz."]));
}
