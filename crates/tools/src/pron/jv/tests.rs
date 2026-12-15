use std::io::Write as _;

use super::*;
use crate::testkit::Sandbox;

fn bz2(text: &str) -> Vec<u8> {
    let mut e = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
    e.write_all(text.as_bytes()).unwrap();
    e.finish().unwrap()
}

fn sandbox() -> Sandbox {
    let s = Sandbox::empty();
    s.write(
        "content/freq/jv.tsv",
        "# list\n1\tsega\t6.0\tnusa\n2\tkowe\t5.9\tnusa\n3\tkabeh\t5.8\tnusa\n4\tseneng\t5.7\tnusa\n\
         5\tgeger\t5.6\tnusa\n6\twong\t5.5\tnusa\n7\trare\t3.0\tnusa\n",
    );
    s.write(
        "content/glosses/jv/batch-001.jsonl",
        [("sega", 1), ("Kowé", 2), ("wong", 6), ("rare", 7), ("unranked", 9)]
            .iter()
            .map(|(lemma, rank)| {
                format!(
                    r#"{{"lang":"jv","word":"{lemma}","rank":{rank},"lemma":"{lemma}","senses":[{{"pos":"noun","gloss":{{"arz":"x","ar":"x","en":"x"}}}}]}}"#
                ) + "\n"
            })
            .collect::<String>(),
    );
    s.write(
        "content/lessons/jv/j1.u01.l01.yaml",
        "id: j1.u01.l01\nnew_words:\n  - {word: kabeh}\n  - {word: seneng}\n  - {word: geger}\n",
    );
    s.write("content/pron/overrides.tsv", "# hand\nid\tsore\tsoré\njv\tkabeh\tkabèh\n");
    s
}

fn rows(s: &Sandbox) -> Vec<String> {
    s.read("content/pron/jv.tsv").lines().filter(|l| !l.starts_with('#')).map(str::to_owned).collect()
}

#[test]
fn lists_the_most_frequent_course_lemmas_with_their_source() {
    let s = sandbox();
    s.cli(&["pron", "jv", "--count", "6"]).unwrap();
    assert_eq!(
        rows(&s),
        [
            "sega\tsəgɔ\trules",
            "kowe\tkowe\trules",
            "kabeh\tkabeh\toverride",
            "seneng\tsəneŋ\trules",
            "geger\tgəger\trules",
            "wong\twɔŋ\trules",
        ],
        "frequency order, folded lemmas, unranked words left out"
    );
    let text = s.read("content/pron/jv.tsv");
    assert!(text.starts_with("# Javanese pronunciations"));
    // The file it wrote is what the app reads.
    let dict = PronDict::parse("", &text, "").unwrap();
    assert_eq!(pron::codes(&dict.phones("seneng", CoreLang::Javanese)), "səneŋ");
}

#[test]
fn javanese_wikipedia_settles_the_e_when_its_dump_is_there() {
    let s = sandbox();
    // Wikipedia writes gégér marked; seneng (weak e) and sega stay plain.
    let page = "geger gégér gégér gégér seneng seneng sega séga kabèh kabèh kabèh wòng";
    s.write(
        "data/raw/jvwiki-pages-articles.xml.bz2",
        bz2(&format!(
            "<mediawiki><page><title>T</title><ns>0</ns><revision><text>{page}</text></revision></page></mediawiki>"
        )),
    );
    s.cli(&["pron", "jv"]).unwrap();
    let rows = rows(&s);
    assert!(rows.contains(&"geger\tgeger\tjvwiki".into()), "{rows:?}");
    assert!(rows.contains(&"seneng\tsəneŋ\trules".into()), "no marked spelling: the rules stand");
    assert!(rows.contains(&"sega\tsəgɔ\trules".into()), "one marked use is too few");
    assert!(rows.contains(&"kabeh\tkabeh\toverride".into()), "overrides beat the dump");
    assert!(rows.contains(&"rare\trare\trules".into()));
    // An explicit --dump that is missing is an error.
    assert!(s.cli(&["pron", "jv", "--dump", "missing.bz2"]).is_err());
}

#[test]
fn a_marked_spelling_needs_a_fair_share_of_the_uses() {
    let wanted: HashSet<&str> = ["dheweke", "lemah"].into_iter().collect();
    let counts: HashMap<String, u64> =
        [("dheweke", 50), ("dhéwéké", 40), ("dhèwèké", 4), ("lemah", 1000), ("lémah", 5), ("omah", 9)]
            .into_iter()
            .map(|(w, n)| (w.to_string(), n))
            .collect();
    let picked = pick_marked(&counts, &wanted);
    assert_eq!(picked.get("dheweke").map(String::as_str), Some("dhéwéké"));
    assert_eq!(picked.get("lemah"), None, "5 of 1,005 uses is noise");
    assert_eq!(picked.len(), 1);
}
