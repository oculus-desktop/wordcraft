//! A drop cap's framed paragraph keeps with the paragraph it starts.

use super::cnf_style::{docx, part};

#[test]
fn a_drop_cap_frame_is_written_with_keep_next() {
    let body = r#"<w:p><w:pPr><w:keepNext/><w:framePr w:dropCap="drop" w:lines="3" w:wrap="around" w:vAnchor="text" w:hAnchor="text"/></w:pPr><w:r><w:rPr><w:sz w:val="117"/></w:rPr><w:t>T</w:t></w:r></w:p><w:p><w:r><w:t>he rest of the paragraph.</w:t></w:r></w:p>"#;
    let mut doc = wordcraft_docx::read(&docx(body, None)).unwrap();
    for pass in 0..2 {
        let out = wordcraft_docx::write(&doc).unwrap();
        let xml = part(&out, "word/document.xml");
        let frame = xml.split("</w:p>").next().unwrap();
        assert!(frame.contains("w:framePr") && frame.contains("<w:keepNext/>"), "pass {pass}: {frame}");
        assert_eq!(xml.matches("w:keepNext").count(), 1, "pass {pass}: {xml}");
        doc = wordcraft_docx::read(&out).unwrap();
    }
}

#[test]
fn a_drop_cap_keeps_its_frame_height_and_leaves_the_next_mark_alone() {
    let body = r#"<w:p><w:pPr><w:keepNext/><w:framePr w:dropCap="drop" w:lines="3" w:wrap="around" w:vAnchor="text" w:hAnchor="text"/><w:spacing w:line="951" w:lineRule="exact"/><w:textAlignment w:val="baseline"/><w:rPr><w:sz w:val="117"/></w:rPr></w:pPr><w:r><w:rPr><w:sz w:val="117"/></w:rPr><w:t>T</w:t></w:r></w:p><w:p><w:r><w:t>he rest of the paragraph.</w:t></w:r></w:p>"#;
    let doc = wordcraft_docx::read(&docx(body, None)).unwrap();
    let xml = part(&wordcraft_docx::write(&doc).unwrap(), "word/document.xml");
    let (frame, rest) = xml.split_once("</w:p>").unwrap();
    assert!(frame.contains(r#"w:line="951" w:lineRule="exact""#), "{frame}");
    assert!(frame.contains(r#"<w:textAlignment w:val="baseline"/>"#), "{frame}");
    assert!(frame.split_once("<w:r>").unwrap().0.contains(r#"<w:sz w:val="117"/>"#), "{frame}");
    let rest = rest.split("</w:p>").next().unwrap();
    assert!(!rest.contains(r#"w:val="117""#), "{rest}");
}
