use super::*;
fn done(name:&str){println!("P12_IMPORT_DONE method={name} pid={}",std::process::id());}
#[test]
fn ip01_valid_one_and_multiple_source_order() {
    let target=parse_bibliography("");
    let one=preview_import(&target,"@book{k,title={One}}").unwrap();assert_eq!(one.disposition(),ImportDisposition::AllEntriesAddable);assert_eq!(one.addable_entries().count(),1);assert_eq!(one.entries()[0].raw,"@book{k,title={One}}");
    let multiple=preview_import(&target,"@misc{z}\n@book{a,title={A}}\n").unwrap();assert_eq!(multiple.entries().iter().map(|e|e.key).collect::<Vec<_>>(),vec!["z","a"]);assert_eq!(multiple.addable_entries().count(),2);
    done("ip01_valid_one_and_multiple_source_order");
}
#[test]
fn ip02_existing_conflict_and_ambiguous_target_refusal() {
    let target=parse_bibliography("@book{k,title={Old}}");let p=preview_import(&target,"@book{k,title={New}}\n@misc{new}").unwrap();
    assert_eq!(p.disposition(),ImportDisposition::BlockedByExistingKeys);assert_eq!(p.entries()[0].classification,EntryClassification::ExistingConflict);assert_eq!(p.entries()[0].existing.as_ref().unwrap().raw,"@book{k,title={Old}}");assert_eq!(p.addable_entries().map(|e|e.key).collect::<Vec<_>>(),vec!["new"]);
    let ambiguous=parse_bibliography("@misc{k}\n@book{k,title={Other}}");assert_eq!(preview_import(&ambiguous,"@misc{new}").unwrap_err(),ImportRefusal::DuplicateKeys{side:ImportSide::Existing,keys:vec!["k".into()]});
    done("ip02_existing_conflict_and_ambiguous_target_refusal");
}
#[test]
fn ip03_incoming_duplicate_whole_refusal() {
    let target=parse_bibliography("");
    for input in ["@misc{k}\n@misc{k}","@book{k,title={A}}\n@book{k,title={B}}\n@misc{otherwiseaddable}"] {
        assert_eq!(preview_import(&target,input).unwrap_err(),ImportRefusal::DuplicateKeys{side:ImportSide::Candidate,keys:vec!["k".into()]});
    }done("ip03_incoming_duplicate_whole_refusal");
}
#[test]
fn ip04_exact_existing_raw_entry_and_key_identity() {
    let target=parse_bibliography("% surrounding target\n@book{k,title={A}}\n");let p=preview_import(&target,"\n@book{k,title={A}} % different outer trivia\n").unwrap();
    assert_eq!(p.entries()[0].classification,EntryClassification::ExistingIdentical);assert_eq!(p.disposition(),ImportDisposition::BlockedByExistingKeys);assert_eq!(p.addable_entries().count(),0);
    let changed=preview_import(&target,"@book{k, title = {A}}").unwrap();assert_eq!(changed.entries()[0].classification,EntryClassification::ExistingConflict);
    assert_eq!(preview_import(&target,"@book{K,title={A}}").unwrap().entries()[0].classification,EntryClassification::Addable);
    done("ip04_exact_existing_raw_entry_and_key_identity");
}
#[test]
fn ip05_malformed_partial_and_empty_whole_refusal() {
    let target=parse_bibliography("");assert!(matches!(preview_import(&target,"@misc{good}\n@book{bad,title={Unclosed}"),Err(ImportRefusal::Malformed{side:ImportSide::Candidate,..})));
    let malformed=parse_bibliography("@book{bad,title={Unclosed}");assert!(matches!(preview_import(&malformed,"@misc{new}"),Err(ImportRefusal::Malformed{side:ImportSide::Existing,..})));
    assert_eq!(preview_import(&target,"% no entry\n\u{feff}").unwrap_err(),ImportRefusal::NoCandidateEntries);
    done("ip05_malformed_partial_and_empty_whole_refusal");
}
#[test]
fn ip06_macro_concat_unknown_values_remain_opaque() {
    let target=parse_bibliography("");let input="@custom{k,title=macro # {suffix},unknown=???,year=2026}";let p=preview_import(&target,input).unwrap();
    assert_eq!(p.entries()[0].raw,input);assert_eq!(p.entries()[0].entry_type,"custom");assert_eq!(p.entries()[0].fields.iter().map(|f|f.raw_value).collect::<Vec<_>>(),vec!["macro # {suffix}","???","2026"]);
    assert_eq!(preview_import(&target,"@string{macro={A}}\n@book{k,title=macro}").unwrap_err(),ImportRefusal::UnsupportedDirective);
    assert_eq!(preview_import(&target,"@preamble{opaque}\n@misc{k}").unwrap_err(),ImportRefusal::UnsupportedDirective);
    done("ip06_macro_concat_unknown_values_remain_opaque");
}
#[test]
fn ip07_unicode_nonbmp_exact_byte_and_utf16_spans() {
    let target=parse_bibliography("");let input="% 😀\n@misc{k𝒜,title={β 😀}}";let p=preview_import(&target,input).unwrap();let row=&p.entries()[0];
    assert_eq!(row.key,"k𝒜");assert_eq!(row.span.bytes.start,7);assert_eq!(row.span.utf16.start,5);assert_eq!(&input[row.span.bytes.clone()],row.raw);
    let f=&row.fields[0];assert_eq!(f.raw_value,"{β 😀}");assert_eq!(f.value_span.utf16.length,6);assert_eq!(&input[f.value_span.bytes.clone()],f.raw_value);
    assert_eq!(input.encode_utf16().skip(row.span.utf16.start as usize).take(row.span.utf16.length as usize).collect::<Vec<_>>(),row.raw.encode_utf16().collect::<Vec<_>>());
    done("ip07_unicode_nonbmp_exact_byte_and_utf16_spans");
}
#[test]
fn ip08_logical_feff_crlf_and_trivia_source_unchanged() {
    let existing="\u{feff}% existing\r\n@misc{old}\r\n";let target=parse_bibliography(existing);let input="\u{feff}% Á\r\n \t@book{k,\r\n title={T},\r\n}\r\n% tail\r\n";
    let p=preview_import(&target,input).unwrap();assert_eq!(p.candidate_source().as_bytes(),input.as_bytes());assert_eq!(p.existing_source().as_bytes(),existing.as_bytes());assert_eq!(target.render().as_bytes(),existing.as_bytes());
    assert_eq!(p.entries()[0].raw,"@book{k,\r\n title={T},\r\n}");assert!(std::ptr::eq(p.candidate_source().as_ptr(),input.as_ptr()));assert_eq!(p.entries()[0].fields[0].raw_value,"{T}");
    done("ip08_logical_feff_crlf_and_trivia_source_unchanged");
}
#[test]
fn ip09_quoted_braced_nested_escape_fields_lossless() {
    let target=parse_bibliography("");let input=r#"@book{k,title="A {B} \"C\"",note={D {E} \{F\}}}"#;let p=preview_import(&target,input).unwrap();
    assert_eq!(p.entries()[0].raw,input);assert_eq!(p.entries()[0].fields[0].raw_value,r#""A {B} \"C\"""#);assert_eq!(p.entries()[0].fields[1].raw_value,r#"{D {E} \{F\}}"#);assert_eq!(p.entries()[0].fields.len(),2);
    done("ip09_quoted_braced_nested_escape_fields_lossless");
}
#[test]
fn ip10_exact_candidate_byte_cap_and_lower_exact_cap() {
    let target=parse_bibliography("");let prefix="@misc{k}\n%";let input=format!("{prefix}{}","x".repeat(MAX_CANDIDATE_BYTES-prefix.len()));assert_eq!(input.len(),MAX_CANDIDATE_BYTES);
    let p=preview_import(&target,&input).unwrap();assert_eq!(p.addable_entries().count(),1);assert_eq!(p.candidate_source().len(),MAX_CANDIDATE_BYTES);assert_eq!(p.candidate_source().as_bytes(),input.as_bytes());
    let small="@misc{k}";let limits=ImportPreviewLimits{max_candidate_bytes:small.len(),..Default::default()};assert!(preview_import_with_limits(&target,small,limits).is_ok());
    done("ip10_exact_candidate_byte_cap_and_lower_exact_cap");
}
#[test]
fn ip11_over_byte_entry_and_missing_lower_quotas_refuse() {
    let target=parse_bibliography("");let over="x".repeat(MAX_CANDIDATE_BYTES+1);assert_eq!(preview_import(&target,&over).unwrap_err(),ImportRefusal::ByteQuota{side:ImportSide::Candidate,observed:over.len(),limit:MAX_CANDIDATE_BYTES});
    let entries=(0..256).map(|i|format!("@misc{{k{i}}}\n")).collect::<String>();assert_eq!(preview_import(&target,&entries).unwrap().entries().len(),256);
    let overentries=format!("{entries}@misc{{overflow}}");let huge=ImportPreviewLimits{max_candidate_bytes:usize::MAX,max_entries:usize::MAX,max_preview_bytes:usize::MAX};assert_eq!(preview_import_with_limits(&target,&overentries,huge).unwrap_err(),ImportRefusal::EntryQuota{side:ImportSide::Candidate,observed:257,limit:256});
    let limits=ImportPreviewLimits{max_entries:0,..Default::default()};assert_eq!(preview_import_with_limits(&target,"@misc{k}",limits).unwrap_err(),ImportRefusal::MissingQuota);
    let limits=ImportPreviewLimits{max_preview_bytes:1,..Default::default()};assert_eq!(preview_import_with_limits(&target,"@misc{k}",limits).unwrap_err(),ImportRefusal::PreviewQuota);
    let limits=ImportPreviewLimits{max_entries:1,..Default::default()};assert!(matches!(preview_import_with_limits(&target,"@misc{a}\n@misc{b}",limits),Err(ImportRefusal::EntryQuota{side:ImportSide::Candidate,limit:1,..})));
    done("ip11_over_byte_entry_and_missing_lower_quotas_refuse");
}
#[test]
fn ip12_deterministic_ordering_and_immutable_report_nonmutation() {
    let existing="% baseline\n@book{a,title={Old}}\n";let target=parse_bibliography(existing);let report=target.report().clone();let input="@misc{z}\n@book{a,title={Changed}}\n@misc{M}\n";
    let first=preview_import(&target,input).unwrap();let second=preview_import(&target,input).unwrap();assert_eq!(first,second);assert_eq!(first.disposition(),ImportDisposition::BlockedByExistingKeys);
    assert_eq!(first.entries().iter().map(|e|e.key).collect::<Vec<_>>(),vec!["z","a","M"]);assert_eq!(first.addable_entries().map(|e|e.key).collect::<Vec<_>>(),vec!["z","M"]);
    assert_eq!(*target.report(),report);assert_eq!(target.render(),existing);assert_eq!(first.candidate_source(),input);assert_eq!(first.existing_source(),existing);
    done("ip12_deterministic_ordering_and_immutable_report_nonmutation");
}
