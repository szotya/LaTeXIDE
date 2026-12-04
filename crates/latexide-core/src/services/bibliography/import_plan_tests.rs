//! Standalone cfg(test)=false CLI consumer of normal Core; never a Core unit module.
const COMPILED_SOURCE:&str=env!("P12_PLAN_COMPILED_SOURCE_SHA256");
const BUILD_TRACE:&str=env!("P12_PLAN_BUILD_NONCE");
use latexide_core::services::bibliography::{parse_bibliography,LosslessBibliography,
    import_plan::{plan_import,ImportPlan,ImportPlanLimits as Limits,PlanError,PlanRefusal as Refusal,PlanKind,BoundaryNewline,MAX_APPEND_BYTES},
    import_preview::{ImportPreviewLimits,ImportRefusal,ImportSide}};
#[cfg(unix)] unsafe extern "C" {fn getppid()->i32;}
const OLD:&str="@book{old,title={Original}}";
const NEW:&str="@book{new,title={Incoming}}";
fn make<'e,'i>(target:&LosslessBibliography<'e>,incoming:&'i str,keys:&[&str])->ImportPlan<'e,'i> {
    plan_import(target,incoming,keys,Limits::default()).unwrap()
}
// Test-only string composition; the product exposes no mutation/apply function.
fn rendered(plan:&ImportPlan<'_,'_>,target:&LosslessBibliography<'_>,incoming:&str,keys:&[&str])->String {
    let before=target.source().as_bytes().to_vec();
    let result=match plan.validated_edit(target,incoming,keys).unwrap() {
        Some(edit)=>{assert_eq!(edit.at_byte(),target.source().len());assert_eq!(edit.at_utf16() as usize,target.source().encode_utf16().count());[target.source(),edit.insertion()].concat()},
        None=>target.source().into(),
    };
    assert_eq!(&result.as_bytes()[..before.len()],before);assert_eq!(target.source().as_bytes(),before);result
}
fn refused<T>(result:Result<T,PlanError>,predicate:impl FnOnce(&Refusal)->bool) {
    match result {Err(PlanError::Refused(kind))=>assert!(predicate(&kind),"wrong typed plan refusal {kind:?}"),_=>panic!("expected whole-plan refusal")}
}
fn preview_refused<T>(result:Result<T,PlanError>,predicate:impl FnOnce(&ImportRefusal)->bool) {
    match result {Err(PlanError::Preview(kind))=>assert!(predicate(&kind),"wrong canonical refusal {kind:?}"),_=>panic!("expected canonical whole-refusal")}
}
fn done(name:&str) {
    let nonce=std::env::var("P12_PLAN_NONCE").expect("explicit fresh nonce");assert_eq!(nonce.len(),32);assert!(nonce.bytes().all(|b|b.is_ascii_hexdigit()));
    let parent=std::env::var("P12_PLAN_PARENT").unwrap().parse::<i32>().unwrap();
    #[cfg(unix)] assert_eq!(parent,unsafe{getppid()});
    assert_eq!(std::env::var("P12_PLAN_SOURCE_SHA256").unwrap(),COMPILED_SOURCE);
    assert_ne!(nonce,BUILD_TRACE);
    println!("P12_IMPORT_PLAN_DONE method={name} source={COMPILED_SOURCE} build={BUILD_TRACE} nonce={nonce} pid={} parent={parent}",std::process::id());
}

fn pl01_multiple_new_entries_exact_prefix_and_order() {
    let target=parse_bibliography(OLD);let incoming="% first\n@book{a,title={A}}\n@article{b,title=\"B\"}\n";let keys=["a","b"];let plan=make(&target,incoming,&keys);
    let description=plan.description();assert_eq!(description.kind,PlanKind::Append);assert_eq!(description.inserted_keys,vec!["a","b"]);assert_eq!(description.boundary_newline,BoundaryNewline::Lf);
    let result=rendered(&plan,&target,incoming,&keys);assert_eq!(result,[OLD,"\n",incoming].concat());let report=parse_bibliography(&result);assert_eq!(report.report().entries.iter().map(|e|e.key.as_str()).collect::<Vec<_>>(),["old","a","b"]);
    done("pl01_multiple_new_entries_exact_prefix_and_order");
}
fn pl02_identical_existing_is_explicit_noop() {
    let target=parse_bibliography(OLD);let incoming="% outside trivia\n@book{old,title={Original}}\n% tail";let keys=["old"];let plan=make(&target,incoming,&keys);
    assert_eq!(plan.description().kind,PlanKind::Noop);assert_eq!(plan.description().identical_noop_keys,vec!["old"]);assert_eq!(plan.description().append_bytes,0);assert!(!plan.description().preserves_candidate_trivia);
    assert!(plan.validated_edit(&target,incoming,&keys).unwrap().is_none());assert_eq!(rendered(&plan,&target,incoming,&keys),OLD);
    done("pl02_identical_existing_is_explicit_noop");
}
fn pl03_existing_conflict_cannot_overwrite() {
    let target=parse_bibliography(OLD);let incoming="@book{old,title={Changed}}";
    refused(plan_import(&target,incoming,&["old"],Limits::default()),|e|matches!(e,Refusal::ExistingConflict{keys} if keys==&vec!["old".to_owned()]));assert_eq!(target.source(),OLD);
    done("pl03_existing_conflict_cannot_overwrite");
}
fn pl04_incoming_conflict_and_duplicate_refuse_wholly() {
    let target=parse_bibliography(OLD);
    for incoming in ["@book{x,title={A}}\n@book{x,title={B}}","@book{x,title={A}}\n@book{x,title={A}}"] {
        preview_refused(plan_import(&target,incoming,&["x"],Limits::default()),|e|matches!(e,ImportRefusal::DuplicateKeys{side:ImportSide::Candidate,keys} if keys==&vec!["x".to_owned()]));
    }
    assert_eq!(target.source(),OLD);done("pl04_incoming_conflict_and_duplicate_refuse_wholly");
}
fn pl05_unicode_and_nonbmp_utf16_append_coordinate() {
    let target=parse_bibliography("%😀\n");let incoming="@book{k𝒜,title={β 😀}}";let plan=make(&target,incoming,&["k𝒜"]);let edit=plan.validated_edit(&target,incoming,&["k𝒜"]).unwrap().unwrap();
    assert_eq!(edit.at_byte(),6);assert_eq!(edit.at_utf16(),4);assert_eq!(edit.insertion(),incoming);assert_eq!(rendered(&plan,&target,incoming,&["k𝒜"]),["%😀\n",incoming].concat());
    done("pl05_unicode_and_nonbmp_utf16_append_coordinate");
}
fn pl06_bom_bytes_logical_feff_crlf_and_boundary_policy() {
    // Both leading UTF8 sequences stay exact. Pure str planning does not decode
    // a physical BOM or claim the Runtime/file encoder's acceptance.
    let original=b"\xef\xbb\xbf\xef\xbb\xbf@book{old}\r\n";let text=std::str::from_utf8(original).unwrap();let target=parse_bibliography(text);
    let incoming="\u{feff}% incoming\r\n@book{new,title={Ő}}\r\n";let plan=make(&target,incoming,&["new"]);let result=rendered(&plan,&target,incoming,&["new"]);
    assert_eq!(plan.description().boundary_newline,BoundaryNewline::None);assert_eq!(result.as_bytes(),[original.as_slice(),incoming.as_bytes()].concat());assert!(result.ends_with("\r\n"));
    let no_final="\u{feff}@book{old}\r\n%tail";let second=parse_bibliography(no_final);let p=make(&second,NEW,&["new"]);assert_eq!(p.description().boundary_newline,BoundaryNewline::Crlf);assert_eq!(rendered(&p,&second,NEW,&["new"]),[no_final,"\r\n",NEW].concat());
    done("pl06_bom_bytes_logical_feff_crlf_and_boundary_policy");
}
fn pl07_raw_comments_field_values_and_selected_source_order() {
    let target=parse_bibliography(OLD);let incoming="%head\n@book{skip,title={S}} %between\n@book{a, TITLE = \"A\"}\r\n%middle\r\n@book{b,title={macro # {B}}}%tail";let keys=["a","b"];let plan=make(&target,incoming,&keys);
    let exact="%head\n %between\n@book{a, TITLE = \"A\"}\r\n%middle\r\n@book{b,title={macro # {B}}}%tail";assert_eq!(rendered(&plan,&target,incoming,&keys),[OLD,"\n",exact].concat());assert_eq!(plan.description().inserted_keys,vec!["a","b"]);assert!(!exact.ends_with('\n'));
    done("pl07_raw_comments_field_values_and_selected_source_order");
}
fn pl08_empty_target_empty_selection_and_no_final_newline() {
    let empty=parse_bibliography("");let plan=make(&empty,NEW,&["new"]);assert_eq!(rendered(&plan,&empty,NEW,&["new"]),NEW);assert_eq!(plan.description().boundary_newline,BoundaryNewline::None);
    let target=parse_bibliography(OLD);let plan=make(&target,NEW,&["new"]);let result=rendered(&plan,&target,NEW,&["new"]);assert_eq!(result,[OLD,"\n",NEW].concat());assert!(!result.ends_with('\n'));
    let noop=make(&target,NEW,&[]);assert_eq!(noop.description().kind,PlanKind::Noop);assert_eq!(rendered(&noop,&target,NEW,&[]),OLD);
    let subset="@book{a}\n@book{b}";let reduced=make(&empty,subset,&["a"]);assert_eq!(rendered(&reduced,&empty,subset,&["a"]),"@book{a}\n");
    preview_refused(plan_import(&target,"",&[],Limits::default()),|e|matches!(e,ImportRefusal::NoCandidateEntries));
    done("pl08_empty_target_empty_selection_and_no_final_newline");
}
fn pl09_selection_mismatch_and_forged_display_are_not_authority() {
    let target=parse_bibliography(OLD);let incoming="@book{a}\n@book{b}";
    for keys in [vec!["missing"],vec!["a","a"],vec!["b","a"]] {refused(plan_import(&target,incoming,&keys,Limits::default()),|e|matches!(e,Refusal::SelectionMismatch));}
    let plan=make(&target,incoming,&["a"]);let original=plan.description();let mut copied=original.clone();copied.selected_keys=vec!["b".into()];copied.target_sha256="forged".into();
    refused(plan.validated_edit(&target,incoming,&["b"]),|e|matches!(e,Refusal::SelectionMismatch));assert_eq!(plan.description(),original);assert_ne!(copied,original);plan.revalidate(&target,incoming,&["a"]).unwrap();
    done("pl09_selection_mismatch_and_forged_display_are_not_authority");
}
fn pl10_stale_target_and_candidate_digests_refuse_edit() {
    let target=parse_bibliography(OLD);let plan=make(&target,NEW,&["new"]);let target_digest=plan.preconditions().target_sha256().to_owned();let incoming_digest=plan.preconditions().incoming_sha256().to_owned();
    let changed_target=parse_bibliography("@book{old,title={Modified}}");assert_eq!(changed_target.source().len(),OLD.len());
    refused(plan.validated_edit(&changed_target,NEW,&["new"]),|e|matches!(e,Refusal::StaleTarget));
    let changed_incoming="@book{new,title={Replaced}}";assert_eq!(changed_incoming.len(),NEW.len());refused(plan.validated_edit(&target,changed_incoming,&["new"]),|e|matches!(e,Refusal::StaleIncoming));
    assert_eq!(plan.preconditions().target_sha256(),target_digest);assert_eq!(plan.preconditions().incoming_sha256(),incoming_digest);assert_ne!(target_digest,incoming_digest);plan.revalidate(&target,NEW,&["new"]).unwrap();
    done("pl10_stale_target_and_candidate_digests_refuse_edit");
}
fn pl11_frozen_lower_only_input_append_result_and_entry_quotas() {
    let target=parse_bibliography(OLD);let exact=NEW.len()+1;
    let limits=Limits{max_append_bytes:exact,max_result_bytes:OLD.len()+exact,..Limits::default()};let plan=plan_import(&target,NEW,&["new"],limits).unwrap();assert_eq!(plan.description().append_bytes,exact);assert_eq!(plan.preconditions().limits().append_bytes,exact);plan.revalidate(&target,NEW,&["new"]).unwrap();
    refused(plan_import(&target,NEW,&["new"],Limits{max_append_bytes:1,..Limits::default()}),|e|matches!(e,Refusal::AppendQuota{limit:1,..}));
    refused(plan_import(&target,NEW,&["new"],Limits{max_result_bytes:OLD.len()+exact-1,..Limits::default()}),|e|matches!(e,Refusal::ResultByteQuota{..}));
    refused(plan_import(&target,NEW,&[],Limits{max_append_bytes:0,..Limits::default()}),|e|matches!(e,Refusal::MissingQuota));
    preview_refused(plan_import(&target,NEW,&["new"],Limits{preview:ImportPreviewLimits{max_entries:0,..ImportPreviewLimits::default()},..Limits::default()}),|e|matches!(e,ImportRefusal::MissingQuota));
    let two=parse_bibliography("@book{a}\n@book{b}");refused(plan_import(&two,NEW,&["new"],Limits{preview:ImportPreviewLimits{max_entries:2,..ImportPreviewLimits::default()},..Limits::default()}),|e|matches!(e,Refusal::ResultEntryQuota{observed:3,limit:2}));
    let too_large="x".repeat(262145);preview_refused(plan_import(&target,&too_large,&["new"],Limits{preview:ImportPreviewLimits{max_candidate_bytes:usize::MAX,max_entries:usize::MAX,max_preview_bytes:usize::MAX},max_append_bytes:usize::MAX,max_result_bytes:usize::MAX}),|e|matches!(e,ImportRefusal::ByteQuota{limit:262144,..}));
    let empty=parse_bibliography("");let upper=plan_import(&empty,NEW,&["new"],Limits{max_append_bytes:usize::MAX,max_result_bytes:usize::MAX,..Limits::default()}).unwrap();assert_eq!(upper.preconditions().limits().append_bytes,MAX_APPEND_BYTES);assert_eq!(upper.preconditions().limits().result_bytes,latexide_core::MAX_FILE_BYTES);
    done("pl11_frozen_lower_only_input_append_result_and_entry_quotas");
}
fn pl12_mixed_error_is_all_or_none_and_inputs_remain_unchanged() {
    let target=parse_bibliography(OLD);let report=format!("{:?}",target.report());
    let mixed="@book{new,title={N}}\n@book{old,title={Conflict}}";refused(plan_import(&target,mixed,&["new"],Limits::default()),|e|matches!(e,Refusal::ExistingConflict{..}));
    let partial="@book{new,title={N}}\n@book{broken,title={unterminated";preview_refused(plan_import(&target,partial,&["new"],Limits::default()),|e|matches!(e,ImportRefusal::Malformed{..}));
    let safe="%head\n@book{old,title={Original}}\n@book{new,title={N}}\n%tail";let plan=make(&target,safe,&["old","new"]);let exact="%head\n\n@book{new,title={N}}\n%tail";assert_eq!(rendered(&plan,&target,safe,&["old","new"]),[OLD,"\n",exact].concat());assert_eq!(plan.description().identical_noop_keys,vec!["old"]);
    assert_eq!(target.source(),OLD);assert_eq!(format!("{:?}",target.report()),report);assert_eq!(mixed,"@book{new,title={N}}\n@book{old,title={Conflict}}");assert_eq!(safe,"%head\n@book{old,title={Original}}\n@book{new,title={N}}\n%tail");
    done("pl12_mixed_error_is_all_or_none_and_inputs_remain_unchanged");
}

const CASES:[&str;12]=[
    "pl01_multiple_new_entries_exact_prefix_and_order",
    "pl02_identical_existing_is_explicit_noop",
    "pl03_existing_conflict_cannot_overwrite",
    "pl04_incoming_conflict_and_duplicate_refuse_wholly",
    "pl05_unicode_and_nonbmp_utf16_append_coordinate",
    "pl06_bom_bytes_logical_feff_crlf_and_boundary_policy",
    "pl07_raw_comments_field_values_and_selected_source_order",
    "pl08_empty_target_empty_selection_and_no_final_newline",
    "pl09_selection_mismatch_and_forged_display_are_not_authority",
    "pl10_stale_target_and_candidate_digests_refuse_edit",
    "pl11_frozen_lower_only_input_append_result_and_entry_quotas",
    "pl12_mixed_error_is_all_or_none_and_inputs_remain_unchanged",
];
fn main() {
    let args=std::env::args().skip(1).collect::<Vec<_>>();assert_eq!(args.len(),1,"exactly one case or --list required");
    if args[0]=="--list" {for name in CASES {println!("{name}");}return;}
    match args[0].as_str() {
        "pl01_multiple_new_entries_exact_prefix_and_order"=>pl01_multiple_new_entries_exact_prefix_and_order(),
        "pl02_identical_existing_is_explicit_noop"=>pl02_identical_existing_is_explicit_noop(),
        "pl03_existing_conflict_cannot_overwrite"=>pl03_existing_conflict_cannot_overwrite(),
        "pl04_incoming_conflict_and_duplicate_refuse_wholly"=>pl04_incoming_conflict_and_duplicate_refuse_wholly(),
        "pl05_unicode_and_nonbmp_utf16_append_coordinate"=>pl05_unicode_and_nonbmp_utf16_append_coordinate(),
        "pl06_bom_bytes_logical_feff_crlf_and_boundary_policy"=>pl06_bom_bytes_logical_feff_crlf_and_boundary_policy(),
        "pl07_raw_comments_field_values_and_selected_source_order"=>pl07_raw_comments_field_values_and_selected_source_order(),
        "pl08_empty_target_empty_selection_and_no_final_newline"=>pl08_empty_target_empty_selection_and_no_final_newline(),
        "pl09_selection_mismatch_and_forged_display_are_not_authority"=>pl09_selection_mismatch_and_forged_display_are_not_authority(),
        "pl10_stale_target_and_candidate_digests_refuse_edit"=>pl10_stale_target_and_candidate_digests_refuse_edit(),
        "pl11_frozen_lower_only_input_append_result_and_entry_quotas"=>pl11_frozen_lower_only_input_append_result_and_entry_quotas(),
        "pl12_mixed_error_is_all_or_none_and_inputs_remain_unchanged"=>pl12_mixed_error_is_all_or_none_and_inputs_remain_unchanged(),
        _=>panic!("unknown case; no fallback"),
    }
}
