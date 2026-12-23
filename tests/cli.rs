use std::path::PathBuf;
use std::process::Command;

/// A small font with these characters, made here so that no font of others is needed.
/// The ones in `empty` get a glyph without an outline.
fn font(chars: &str, empty: &str) -> Vec<u8> {
    let mut all: Vec<char> = chars.chars().chain(empty.chars()).collect();
    all.sort();
    all.dedup();
    let n = all.len() as u16 + 1;
    let b16 = |v: &[i32]| v.iter().flat_map(|x| (*x as u16).to_be_bytes()).collect::<Vec<u8>>();
    let b32 = |v: &[u32]| v.iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<u8>>();

    let mut head = b32(&[0x10000, 0x10000, 0, 0x5F0F3CF5]);
    head.extend(b16(&[0, 1000]));
    head.extend([0; 16]);
    head.extend(b16(&[0, 0, 500, 500, 0, 8, 2, 1, 0])); // long offsets
    let mut hhea = b32(&[0x10000]);
    hhea.extend(b16(&[800, -200, 0, 600, 0, 0, 600, 1, 0, 0, 0, 0, 0, 0, 0, n as i32]));
    let mut maxp = b32(&[0x10000]);
    maxp.extend(b16(&[n as i32]));
    maxp.extend([0; 26]);
    let hmtx = (0..n).flat_map(|_| b16(&[600, 0])).collect::<Vec<u8>>();
    // A triangle
    let mut triangle = b16(&[1, 0, 0, 500, 500, 2, 0]);
    triangle.extend([1, 1, 1]);
    triangle.extend(b16(&[0, 500, -250, 0, 0, 500]));
    triangle.push(0);
    let (mut glyf, mut loca) = (vec![], vec![0u32]);
    glyf.extend(&triangle);
    loca.push(glyf.len() as u32);
    for c in &all {
        if !empty.contains(*c) {
            glyf.extend(&triangle);
        }
        loca.push(glyf.len() as u32);
    }
    let loca = b32(&loca);
    let mut cmap = b16(&[0, 1, 3, 10]);
    cmap.extend(b32(&[12]));
    cmap.extend(b16(&[12, 0]));
    cmap.extend(b32(&[16 + 12 * all.len() as u32, 0, all.len() as u32]));
    for (i, c) in all.iter().enumerate() {
        cmap.extend(b32(&[*c as u32, *c as u32, i as u32 + 1]));
    }

    let tables = [(b"cmap", cmap), (b"glyf", glyf), (b"head", head), (b"hhea", hhea), (b"hmtx", hmtx), (b"loca", loca), (b"maxp", maxp)];
    let mut out = b32(&[0x10000]);
    out.extend(b16(&[tables.len() as i32, 64, 2, 48]));
    let mut at = 12 + 16 * tables.len() as u32;
    let mut body = vec![];
    for (tag, mut data) in tables {
        out.extend(tag);
        out.extend(b32(&[0, at, data.len() as u32]));
        while data.len() % 4 != 0 {
            data.push(0);
        }
        at += data.len() as u32;
        body.extend(data);
    }
    out.extend(body);
    out
}

fn ascii() -> String {
    (' '..='~').collect()
}

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str, files: &[(&str, &str)]) -> Dir {
        let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.ttf"), font(&ascii(), "")).unwrap();
        for (name, text) in files {
            std::fs::create_dir_all(d.join(name).parent().unwrap()).unwrap();
            std::fs::write(d.join(name), text).unwrap();
        }
        Dir(d)
    }

    /// (exit code, what it said)
    fn run(&self, args: &[&str]) -> (i32, String) {
        let o = Command::new(env!("CARGO_BIN_EXE_fontgap")).args(args).current_dir(&self.0).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap() + &String::from_utf8(o.stderr).unwrap())
    }

    /// The missing characters
    fn missing(&self, args: &[&str]) -> String {
        let (_, said) = self.run(&[&["--font", "a.ttf"], args].concat());
        said.lines()
            .filter_map(|l| l.split("  U+").nth(1))
            .map(|l| char::from_u32(u32::from_str_radix(l.split(' ').next().unwrap(), 16).unwrap()).unwrap())
            .collect()
    }
}

#[test]
fn each_kind_of_file() {
    let cases = [
        ("a.json", r#"{"menü": {"start": "Başla", "list": ["\u011f", 5, null]}}"#, "ğş"),
        ("a.arb", r#"{"a": "é", "@a": {"description": "ü"}}"#, "é"),
        ("a.po", "msgid \"\"\nmsgstr \"Last-Translator: Ö\\n\"\n\n# ä\nmsgid \"Stärt\"\nmsgstr \"Ba\"\n\"şla\\n\"\n\nmsgid \"x\"\nmsgid_plural \"ß\"\nmsgstr[0] \"ı\"\n", "ış"),
        ("a.strings", "/* ü */\n\"kéy\" = \"Ş\\\"\\U0130\";\n", "İŞ"),
        ("strings.xml", "<?xml version=\"1.0\"?>\n<resources><!-- ü -->\n<string name=\"ö\">Çok &#x11F; <b>iyi</b> &amp; \\u015f</string><string name=\"b\"><![CDATA[é]]></string></resources>", "Çéğş"),
        ("a.xliff", "<file><trans-unit id=\"a\"><source>é</source><target state=\"x\">ç</target></trans-unit></file>", "ç"),
        ("a.csv", "keys,en,tr\nSTÄRT,\"Go, now\",Başla\n", "ş"),
        ("b.csv", "keys;en;tr\nX;Go;Ğ\n", "Ğ"),
        ("a.tsv", "keys\ten\nX\t\u{201c}hi\u{201d}\n", "\u{201c}\u{201d}"),
        ("a.srt", "1\n00:00:01,000 --> 00:00:02,000\n<i>Çay</i> {\\an8}\u{2026}\n", "Ç\u{2026}"),
        ("a.vtt", "WEBVTT\n\n00:01.000 --> 00:02.000\nça &amp; &nbsp;\n", "\u{a0}ç"),
        ("a.ass", "[Script Info]\nTitle: ü\nDialogue: 0,0:00:01.00,0:00:02.00,Default,,0,0,0,,{\\i1}Hey, ş\\Nx\n", "ş"),
        ("a.rpy", "translate tr strings:\n    # ö\n    old \"Go\"\n    new \"{font=ü}Git ş{/font}\"\nkéy \"Başla\"\n", "ş"),
        ("a.properties", "# ü\nkéy=\\u00e7a\n", "ç"),
        ("a.ftl", "# ü\nhi = Selam\n    ğ\n", "ğ"),
        ("a.yaml", "tr:\n  hi: \"Işık\"\n", "ış"),
        ("a.txt", "→\n", "→"),
        ("plain.weird", "é\n", "é"),
    ];
    for (name, text, want) in cases {
        let d = Dir::new(&format!("kind-{name}"), &[(name, text)]);
        assert_eq!(d.missing(&[name]), want, "{name}");
    }
}

#[test]
fn says_where() {
    let d = Dir::new("where", &[("tr.po", "msgid \"start\"\nmsgstr \"Oyuna başla ve kazan bakalım\"\n"), ("en.po", "msgid \"start\"\nmsgstr \"Start\"\n")]);
    let (code, said) = d.run(&["--font", "a.ttf", "."]);
    assert_eq!(code, 1);
    assert!(said.starts_with("a.ttf cannot show 2 characters of "), "{said}");
    assert!(said.contains("ş  U+015F  latin small letter s with cedilla"), "{said}");
    assert!(said.contains("tr.po:2  start  Oyuna başla ve kazan ba..."), "{said}");
    assert!(said.contains("ok       ") && said.contains(" 2 missing "), "{said}");
}

#[test]
fn renpy_checks_dialogue_and_translations_in_a_folder() {
    let rpy = r#"define e = Character("Ü")
voice "Ö.ogg"
init python:
    "Ä"
$ label = "È"
translate tr strings: # Ç
    old "Café"
    new "{font=Ö}Çay{/font}"
new "À"
e "She said \"İyi\". {{ok}" # Æ "not part of the text"
"Güle güle"
"#;
    let d = Dir::new("renpy-folder", &[("tl/tr/dialogue.RPY", rpy)]);
    let (code, said) = d.run(&["--font", "a.ttf", "."]);
    assert_eq!(code, 1, "{said}");
    assert_eq!(d.missing(&["."]), "Çéüİ");
    assert!(said.contains("dialogue.RPY:10  e"), "{said}");
}

#[test]
fn all_is_well() {
    let d = Dir::new("well", &[("en.json", r#"{"a": "Hello"}"#)]);
    assert_eq!(d.run(&["--font", "a.ttf", "en.json"]), (0, "a.ttf can show all 4 characters in 1 file.\n".into()));
}

#[test]
fn fallback_fonts() {
    let d = Dir::new("fallback", &[("a.txt", "aş→")]);
    std::fs::write(d.0.join("b.ttf"), font("ş", "")).unwrap();
    assert_eq!(d.missing(&["--font", "b.ttf", "a.txt"]), "→");
}

#[test]
fn an_empty_place_is_no_letter() {
    let d = Dir::new("empty", &[("a.txt", "ş b\u{a0}c")]);
    std::fs::write(d.0.join("a.ttf"), font(&ascii().replace(' ', ""), " ş\u{a0}")).unwrap();
    let (code, said) = d.run(&["--font", "a.ttf", "a.txt"]);
    assert_eq!(code, 1);
    assert!(said.contains("cannot show 1 character of") && said.contains("(the font has it, but empty)"), "{said}");
}

#[test]
fn capitals() {
    let d = Dir::new("capitals", &[("en.txt", "i ß"), ("tr.txt", "iki")]);
    std::fs::write(d.0.join("a.ttf"), font(&(ascii() + "ß"), "")).unwrap();
    assert_eq!(d.missing(&["en.txt", "tr.txt"]), "");
    assert_eq!(d.missing(&["--upper", "en.txt"]), "");
    assert_eq!(d.missing(&["--upper", "tr.txt"]), "İ");
}

#[test]
fn an_accent_of_its_own() {
    let d = Dir::new("accent", &[("a.txt", "e\u{301} x\u{301}")]);
    std::fs::write(d.0.join("a.ttf"), font(&(ascii() + "é"), "")).unwrap();
    let (_, said) = d.run(&["--font", "a.ttf", "a.txt"]);
    assert!(said.contains("cannot show 1 character of") && said.contains("U+0301"), "{said}");
}

#[test]
fn characters_that_only_steer() {
    let d = Dir::new("steer", &[("a.txt", "\u{feff}a\u{200d}b\u{fe0f}\u{200b}\r\n\tc")]);
    assert_eq!(d.missing(&["a.txt"]), "");
}

#[test]
fn list_for_the_atlas() {
    let d = Dir::new("chars", &[("a.txt", "şaab\n")]);
    assert_eq!(d.run(&["--chars", "used.txt", "a.txt"]).0, 0);
    assert_eq!(std::fs::read_to_string(d.0.join("used.txt")).unwrap(), "abş");
}

#[test]
fn other_encodings() {
    let d = Dir::new("encodings", &[]);
    let utf16: Vec<u8> = [0xff, 0xfe].into_iter().chain("\"a\" = \"ş\";".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    std::fs::write(d.0.join("a.strings"), utf16).unwrap();
    assert_eq!(d.missing(&["a.strings"]), "ş");
    std::fs::write(d.0.join("old.srt"), b"1\n\nBa\xfela\n").unwrap();
    let (code, said) = d.run(&["--font", "a.ttf", "old.srt"]);
    assert_eq!(code, 2);
    assert!(said.contains("is not UTF-8 (line 3)"), "{said}");
}

#[test]
fn mistakes_are_explained() {
    let d = Dir::new("mistakes", &[("a.txt", "a"), ("no.ttf", "hello"), ("w.woff2", "wOF2...."), ("bad.json", "{")]);
    for (args, want) in [
        (vec!["--font", "none.ttf", "a.txt"], "none.ttf"),
        (vec!["--font", "no.ttf", "a.txt"], "is not a font"),
        (vec!["--font", "w.woff2", "a.txt"], "web font"),
        (vec!["--font", "a.ttf", "bad.json"], "not valid JSON"),
        (vec!["--font", "a.ttf", "--wrong", "a.txt"], "There is no --wrong"),
        (vec!["a.txt"], "fontgap --font"),
        (vec!["--font"], "needs a file"),
    ] {
        let (code, said) = d.run(&args);
        assert_eq!(code, 2, "{args:?}");
        assert!(said.contains(want), "{args:?}: {said}");
    }
}
