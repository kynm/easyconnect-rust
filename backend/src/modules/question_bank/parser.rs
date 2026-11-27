use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Cursor, Read};

const MAX_XML_BYTES: u64 = 24 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParsedOption {
    pub content: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParsedQuestion {
    pub content: String,
    pub question_type: String,
    pub score: String,
    pub options: Vec<ParsedOption>,
    pub answer_verified: bool,
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedExamDocument {
    pub title: String,
    pub source_format: String,
    pub raw_paragraphs: usize,
    pub questions: Vec<ParsedQuestion>,
    pub warnings: Vec<String>,
}

/// Parses an uploaded exam file (`.docx`, `.xlsx`, `.txt`) into structured staging questions.
pub fn parse_exam_bytes(filename: &str, bytes: &[u8]) -> Result<ParsedExamDocument, String> {
    let lower = filename.trim().to_ascii_lowercase();
    let default_title = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("Đề nhập mới")
        .rsplit_once('.')
        .map(|(stem, _)| stem.to_string())
        .unwrap_or_else(|| "Đề nhập mới".to_string());

    if lower.ends_with(".docx") {
        let paragraphs = extract_docx_paragraphs(bytes)?;
        let (questions, warnings) = parse_text_lines_to_questions(&paragraphs);
        return Ok(ParsedExamDocument {
            title: default_title,
            source_format: "docx".to_string(),
            raw_paragraphs: paragraphs.len(),
            questions,
            warnings,
        });
    }

    if lower.ends_with(".xlsx") {
        return parse_xlsx_bytes(&default_title, bytes);
    }

    if lower.ends_with(".txt") || lower.ends_with(".md") {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "Tệp văn bản không phải UTF-8 hợp lệ.".to_string())?;
        let lines: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect();
        let (questions, warnings) = parse_text_lines_to_questions(&lines);
        return Ok(ParsedExamDocument {
            title: default_title,
            source_format: "txt".to_string(),
            raw_paragraphs: lines.len(),
            questions,
            warnings,
        });
    }

    Err("Định dạng tệp chưa được hỗ trợ. Chỉ chấp nhận .docx, .xlsx, .txt.".to_string())
}

fn extract_docx_paragraphs(bytes: &[u8]) -> Result<Vec<String>, String> {
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|_| "Tệp .docx không hợp lệ (ZIP lỗi).".to_string())?;
    let xml_str = read_optional_zip_string(&mut archive, "word/document.xml")?
        .ok_or_else(|| "Không tìm thấy word/document.xml trong tệp .docx.".to_string())?;

    let mut reader = Reader::from_str(&xml_str);
    reader.config_mut().trim_text(false);

    let mut paragraphs = Vec::new();
    let mut current_p = String::new();
    let mut in_text = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"w:p" => current_p.clear(),
                b"w:t" => in_text = true,
                b"w:br" => current_p.push(' '),
                _ => {}
            },
            Ok(Event::Text(e)) => {
                if in_text && let Ok(decoded) = e.unescape() {
                    current_p.push_str(&decoded);
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"w:t" => in_text = false,
                b"w:p" => {
                    let trimmed = current_p.trim();
                    if !trimmed.is_empty() {
                        paragraphs.push(trimmed.to_string());
                    }
                    current_p.clear();
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err("Cấu trúc XML trong .docx bị hỏng.".to_string()),
            _ => {}
        }
    }

    Ok(paragraphs)
}

fn parse_xlsx_bytes(title: &str, bytes: &[u8]) -> Result<ParsedExamDocument, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| "Tệp .xlsx không hợp lệ.".to_string())?;

    let shared_strings = read_optional_zip_string(&mut archive, "xl/sharedStrings.xml")?
        .map(|xml| extract_shared_strings(&xml))
        .unwrap_or_default();

    let sheet_xml = read_optional_zip_string(&mut archive, "xl/worksheets/sheet1.xml")?
        .ok_or_else(|| "Không tìm thấy xl/worksheets/sheet1.xml trong tệp .xlsx.".to_string())?;

    let rows = extract_xlsx_rows(&sheet_xml, &shared_strings)?;
    let mut row_iter = rows.into_iter();
    let Some(header) = row_iter.next() else {
        return Err("Bảng tính trống.".to_string());
    };

    let headers: Vec<String> = header
        .into_iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();

    let col_q = find_col(
        &headers,
        &["question", "cau hoi", "câu hỏi", "content", "noi dung"],
    );
    let col_a = find_col(&headers, &["a", "option a", "phuong an a", "đáp án a"]);
    let col_b = find_col(&headers, &["b", "option b", "phuong an b", "đáp án b"]);
    let col_c = find_col(&headers, &["c", "option c", "phuong an c", "đáp án c"]);
    let col_d = find_col(&headers, &["d", "option d", "phuong an d", "đáp án d"]);
    let col_ans = find_col(&headers, &["answer", "dap an", "đáp án", "correct"]);
    let col_score = find_col(&headers, &["score", "diem", "điểm"]);
    let col_type = find_col(&headers, &["type", "loai", "loại"]);

    let q_idx = col_q.unwrap_or(0);
    let mut questions = Vec::new();
    let mut warnings = Vec::new();
    let mut raw_rows = 0usize;

    for (idx, row) in row_iter.enumerate() {
        raw_rows += 1;
        let q_text = row.get(q_idx).map(|s| s.trim()).unwrap_or("");
        if q_text.is_empty() {
            continue;
        }
        let ans_raw = col_ans
            .and_then(|i| row.get(i))
            .map(|s| s.trim())
            .unwrap_or("");
        let ans_upper = ans_raw.to_ascii_uppercase();
        let score_raw = col_score
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "1.00".to_string());
        let q_type = col_type
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_ascii_uppercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if ans_upper.contains(',') {
                    "MULTIPLE_CHOICE".to_string()
                } else {
                    "SINGLE_CHOICE".to_string()
                }
            });

        let mut options = Vec::new();
        for (label, maybe_col) in [("A", col_a), ("B", col_b), ("C", col_c), ("D", col_d)] {
            if let Some(ci) = maybe_col
                && let Some(opt_text) = row.get(ci).map(|s| s.trim()).filter(|s| !s.is_empty())
            {
                let is_correct = ans_upper
                    .split([',', ';', ' '])
                    .any(|tok| tok.trim() == label);
                options.push(ParsedOption {
                    content: opt_text.to_string(),
                    is_correct,
                });
            }
        }

        let answer_verified = options.iter().any(|o| o.is_correct);
        if !answer_verified {
            warnings.push(format!(
                "Dòng {}: câu hỏi chưa xác định được đáp án đúng.",
                idx + 2
            ));
        }

        questions.push(ParsedQuestion {
            content: q_text.to_string(),
            question_type: q_type,
            score: score_raw,
            options,
            answer_verified,
            explanation: None,
        });
    }

    Ok(ParsedExamDocument {
        title: title.to_string(),
        source_format: "xlsx".to_string(),
        raw_paragraphs: raw_rows,
        questions,
        warnings,
    })
}

fn read_optional_zip_string(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    name: &str,
) -> Result<Option<String>, String> {
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(_) => return Err("Không đọc được mục XML trong tệp.".into()),
    };
    if entry.size() > MAX_XML_BYTES {
        return Err("Nội dung XML sau giải nén vượt 24 MiB.".into());
    }
    let mut out = String::new();
    entry
        .take(MAX_XML_BYTES + 1)
        .read_to_string(&mut out)
        .map_err(|_| "Không đọc được nội dung XML trong tệp.".to_string())?;
    if out.len() as u64 > MAX_XML_BYTES {
        return Err("Nội dung XML sau giải nén vượt 24 MiB.".into());
    }
    Ok(Some(out))
}

fn extract_shared_strings(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut strings = Vec::new();
    let mut in_si = false;
    let mut in_t = false;
    let mut curr = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"si" => {
                    in_si = true;
                    curr.clear();
                }
                b"t" if in_si => in_t = true,
                _ => {}
            },
            Ok(Event::Text(e)) if in_si && in_t => {
                if let Ok(decoded) = e.unescape() {
                    curr.push_str(&decoded);
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"t" => in_t = false,
                b"si" => {
                    in_si = false;
                    strings.push(curr.clone());
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    strings
}

fn col_ref_to_index(cell_ref: &str) -> usize {
    let mut idx = 0usize;
    for b in cell_ref.bytes() {
        if b.is_ascii_alphabetic() {
            idx = idx * 26 + ((b.to_ascii_uppercase() - b'A') as usize + 1);
        } else {
            break;
        }
    }
    idx.saturating_sub(1)
}

fn extract_xlsx_rows(xml: &str, shared: &[String]) -> Result<Vec<Vec<String>>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut curr_row: HashMap<usize, String> = HashMap::new();
    let mut curr_col: usize = 0;
    let mut curr_type = String::new();
    let mut in_val = false;
    let mut in_t = false;
    let mut cell_buf = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"row" => curr_row.clear(),
                b"c" => {
                    curr_type.clear();
                    cell_buf.clear();
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"r" => {
                                if let Ok(v) = attr.unescape_value() {
                                    curr_col = col_ref_to_index(&v);
                                }
                            }
                            b"t" => {
                                if let Ok(v) = attr.unescape_value() {
                                    curr_type = v.to_string();
                                }
                            }
                            _ => {}
                        }
                    }
                }
                b"v" => {
                    in_val = true;
                    cell_buf.clear();
                }
                b"t" => {
                    in_t = true;
                }
                _ => {}
            },
            Ok(Event::Text(e)) if in_val || in_t => {
                if let Ok(decoded) = e.unescape() {
                    cell_buf.push_str(&decoded);
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"v" => in_val = false,
                b"t" => in_t = false,
                b"c" => {
                    let val = if curr_type == "s" {
                        cell_buf
                            .trim()
                            .parse::<usize>()
                            .ok()
                            .and_then(|idx| shared.get(idx))
                            .cloned()
                            .unwrap_or_default()
                    } else {
                        cell_buf.trim().to_string()
                    };
                    if !val.is_empty() {
                        curr_row.insert(curr_col, val);
                    }
                    curr_col += 1;
                }
                b"row" => {
                    let max_col = curr_row.keys().copied().max().unwrap_or(0);
                    if !curr_row.is_empty() {
                        let mut dense = vec![String::new(); max_col + 1];
                        for (c_idx, text) in curr_row.drain() {
                            if let Some(slot) = dense.get_mut(c_idx) {
                                *slot = text;
                            }
                        }
                        rows.push(dense);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err("XML trong .xlsx bị hỏng.".to_string()),
            _ => {}
        }
    }
    Ok(rows)
}

fn find_col(headers: &[String], candidates: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|h| candidates.iter().any(|c| h == c || h.contains(c)))
}

fn parse_text_lines_to_questions(lines: &[String]) -> (Vec<ParsedQuestion>, Vec<String>) {
    let mut questions: Vec<ParsedQuestion> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut current: Option<ParsedQuestion> = None;

    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(q_body) = strip_question_prefix(trimmed) {
            if let Some(prev) = current.take() {
                finalize_question(prev, &mut questions, &mut warnings);
            }
            current = Some(ParsedQuestion {
                content: q_body.to_string(),
                question_type: "SINGLE_CHOICE".to_string(),
                score: "1.00".to_string(),
                options: Vec::new(),
                answer_verified: false,
                explanation: None,
            });
            continue;
        }

        if let Some(ref mut q) = current {
            if let Some((is_marked_correct, opt_body)) = strip_option_prefix(trimmed) {
                q.options.push(ParsedOption {
                    content: opt_body.to_string(),
                    is_correct: is_marked_correct,
                });
                if is_marked_correct {
                    q.answer_verified = true;
                }
            } else if let Some(ans_str) = strip_answer_line(trimmed) {
                apply_answer_hint(q, ans_str);
            } else if q.options.is_empty() {
                q.content.push('\n');
                q.content.push_str(trimmed);
            }
        }
    }

    if let Some(last) = current.take() {
        finalize_question(last, &mut questions, &mut warnings);
    }

    (questions, warnings)
}

fn finalize_question(
    mut q: ParsedQuestion,
    out: &mut Vec<ParsedQuestion>,
    warnings: &mut Vec<String>,
) {
    let correct_count = q.options.iter().filter(|o| o.is_correct).count();
    if correct_count > 1 {
        q.question_type = "MULTIPLE_CHOICE".to_string();
    } else if q.options.is_empty() {
        q.question_type = "ESSAY".to_string();
    }
    if correct_count == 0 && !q.options.is_empty() {
        warnings.push(format!(
            "Câu {} cần giáo viên xác nhận đáp án đúng.",
            out.len() + 1
        ));
    }
    out.push(q);
}

fn strip_question_prefix(line: &str) -> Option<&str> {
    let lower = line.to_ascii_lowercase();
    for prefix in ["câu ", "cau ", "question ", "bài ", "bai "] {
        if lower.starts_with(prefix) {
            let rest = &line[prefix.len()..];
            let digit_end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
            if digit_end > 0 {
                let after = rest[digit_end..].trim_start_matches([':', '.', ')', '-', ' ']);
                if !after.is_empty() {
                    return Some(after);
                }
            }
        }
    }
    let digit_end = line.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
    if digit_end > 0 && line.len() > digit_end {
        let sep = line.as_bytes()[digit_end];
        if matches!(sep, b'.' | b')') {
            let after = line[digit_end + 1..].trim();
            if !after.is_empty() {
                return Some(after);
            }
        }
    }
    None
}

fn strip_option_prefix(line: &str) -> Option<(bool, &str)> {
    let (marked, clean) = if let Some(rest) = line.strip_prefix('*') {
        (true, rest.trim_start())
    } else {
        (false, line)
    };
    let bytes = clean.as_bytes();
    if bytes.len() >= 3
        && matches!(bytes[0], b'A'..=b'F' | b'a'..=b'f')
        && matches!(bytes[1], b'.' | b')' | b':')
    {
        let body = clean[2..].trim();
        if !body.is_empty() {
            return Some((marked, body));
        }
    }
    None
}

fn strip_answer_line(line: &str) -> Option<&str> {
    let lower = line.to_ascii_lowercase();
    for p in ["đáp án:", "dap an:", "answer:", "ans:"] {
        if lower.starts_with(p) {
            return Some(line[p.len()..].trim());
        }
    }
    None
}

fn apply_answer_hint(q: &mut ParsedQuestion, ans_str: &str) {
    let tokens: Vec<String> = ans_str
        .split([',', ';', ' '])
        .map(|t| t.trim().to_ascii_uppercase())
        .filter(|t| !t.is_empty())
        .collect();
    for (idx, opt) in q.options.iter_mut().enumerate() {
        let letter = ((b'A' + idx as u8) as char).to_string();
        if tokens.contains(&letter) {
            opt.is_correct = true;
            q.answer_verified = true;
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parses_text_exam_with_marked_and_answer_lines() {
        let raw = b"Cau 1: 2 + 2 = ?\nA. 3\n*B. 4\nC. 5\nCau 2: Chon so chan:\nA. 1\nB. 2\nC. 4\nDap an: B, C\n";
        let doc = parse_exam_bytes("de_toan.txt", raw).unwrap();
        assert_eq!(doc.questions.len(), 2);
        assert!(doc.questions[0].answer_verified);
        assert!(doc.questions[0].options[1].is_correct);
        assert_eq!(doc.questions[1].question_type, "MULTIPLE_CHOICE");
        assert!(doc.questions[1].options[1].is_correct);
        assert!(doc.questions[1].options[2].is_correct);
    }

    #[test]
    fn parses_docx_zip_xml() {
        let mut buf = Vec::new();
        {
            let mut zw = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("word/document.xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8"?>
                <w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
                  <w:body>
                    <w:p><w:r><w:t>Cau 1: Thu do cua Viet Nam la gi?</w:t></w:r></w:p>
                    <w:p><w:r><w:t>*A. Ha Noi</w:t></w:r></w:p>
                    <w:p><w:r><w:t>B. Da Nang</w:t></w:r></w:p>
                  </w:body>
                </w:document>"#,
            )
            .unwrap();
            zw.finish().unwrap();
        }
        let doc = parse_exam_bytes("dia_ly.docx", &buf).unwrap();
        assert_eq!(doc.source_format, "docx");
        assert_eq!(doc.questions.len(), 1);
        assert!(doc.questions[0].answer_verified);
        assert_eq!(doc.questions[0].options[0].content, "Ha Noi");
    }

    #[test]
    fn parses_xlsx_sheet_and_shared_strings() {
        let mut buf = Vec::new();
        {
            let mut zw = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("xl/sharedStrings.xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8"?>
                <sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
                  <si><t>Question</t></si>
                  <si><t>A</t></si>
                  <si><t>B</t></si>
                  <si><t>Answer</t></si>
                  <si><t>5 x 5 = ?</t></si>
                  <si><t>20</t></si>
                  <si><t>25</t></si>
                  <si><t>B</t></si>
                </sst>"#,
            )
            .unwrap();
            zw.start_file("xl/worksheets/sheet1.xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8"?>
                <worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
                  <sheetData>
                    <row r="1">
                      <c r="A1" t="s"><v>0</v></c>
                      <c r="B1" t="s"><v>1</v></c>
                      <c r="C1" t="s"><v>2</v></c>
                      <c r="D1" t="s"><v>3</v></c>
                    </row>
                    <row r="2">
                      <c r="A2" t="s"><v>4</v></c>
                      <c r="B2" t="s"><v>5</v></c>
                      <c r="C2" t="s"><v>6</v></c>
                      <c r="D2" t="s"><v>7</v></c>
                    </row>
                  </sheetData>
                </worksheet>"#,
            )
            .unwrap();
            zw.finish().unwrap();
        }
        let doc = parse_exam_bytes("toan.xlsx", &buf).unwrap();
        assert_eq!(doc.source_format, "xlsx");
        assert_eq!(doc.questions.len(), 1);
        assert_eq!(doc.questions[0].content, "5 x 5 = ?");
        assert!(doc.questions[0].answer_verified);
        assert!(!doc.questions[0].options[0].is_correct);
        assert!(doc.questions[0].options[1].is_correct);
    }
}
