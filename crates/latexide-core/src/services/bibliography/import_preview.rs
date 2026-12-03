//! Explicit local-text import *preview*. A borrowed immutable lossless target
//! is data, never Workspace/edit/Save authority. No I/O or value expansion.
//! Key identity is the existing exact, case-sensitive BibTeX identity. Existing
//! keys block readiness even when the complete raw entry is byte-identical.
use super::{parse_bibliography, FragmentKind, LosslessBibliography};
use crate::contracts::{DiagnosticSeverity, Utf16Range};
use std::{collections::{BTreeMap,BTreeSet},ops::Range};
pub const MAX_CANDIDATE_BYTES:usize=256*1024;
pub const MAX_IMPORT_ENTRIES:usize=256;
pub const MAX_PREVIEW_BYTES:usize=64*1024;

#[derive(Debug,Clone,Copy)]
pub struct ImportPreviewLimits {pub max_candidate_bytes:usize,pub max_entries:usize,pub max_preview_bytes:usize}
impl Default for ImportPreviewLimits {
    fn default()->Self{Self{max_candidate_bytes:MAX_CANDIDATE_BYTES,max_entries:MAX_IMPORT_ENTRIES,max_preview_bytes:MAX_PREVIEW_BYTES}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ImportSide {Existing,Candidate}
#[derive(Debug,Clone,PartialEq)]
pub enum ImportRefusal {
    MissingQuota,
    ByteQuota{side:ImportSide,observed:usize,limit:usize},
    EntryQuota{side:ImportSide,observed:usize,limit:usize},
    PreviewQuota,
    Malformed{side:ImportSide,code:String,range:Utf16Range},
    DuplicateKeys{side:ImportSide,keys:Vec<String>},
    InvalidKey{side:ImportSide,key:String},
    UnsupportedDirective,
    NoCandidateEntries,
    ParserBinding,
}
type Result<T>=std::result::Result<T,ImportRefusal>;
#[derive(Debug,Clone,PartialEq)]
pub struct ImportSpan {pub bytes:Range<usize>,pub utf16:Utf16Range}
#[derive(Debug,Clone,PartialEq)]
pub struct ImportField<'a> {pub name:&'a str,pub raw_value:&'a str,pub name_span:ImportSpan,pub value_span:ImportSpan}
#[derive(Debug,Clone,PartialEq)]
pub struct ExistingEntry<'a> {pub raw:&'a str,pub span:ImportSpan}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum EntryClassification {Addable,ExistingIdentical,ExistingConflict}
#[derive(Debug,Clone,PartialEq)]
pub struct ImportEntry<'e,'i> {
    pub key:&'i str,pub entry_type:String,pub raw:&'i str,pub span:ImportSpan,
    pub fields:Vec<ImportField<'i>>,pub classification:EntryClassification,pub existing:Option<ExistingEntry<'e>>,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ImportDisposition {AllEntriesAddable,BlockedByExistingKeys}
#[derive(Debug,PartialEq)]
pub struct ImportPreview<'e,'i> {
    existing_source:&'e str,candidate_source:&'i str,
    existing_sha256:String,candidate_sha256:String,entries:Vec<ImportEntry<'e,'i>>,disposition:ImportDisposition,
}
impl<'e,'i> ImportPreview<'e,'i> {
    pub fn existing_source(&self)->&'e str{self.existing_source}
    pub fn candidate_source(&self)->&'i str{self.candidate_source}
    pub fn existing_sha256(&self)->&str{&self.existing_sha256}
    pub fn candidate_sha256(&self)->&str{&self.candidate_sha256}
    pub fn entries(&self)->&[ImportEntry<'e,'i>]{&self.entries}
    pub fn disposition(&self)->ImportDisposition{self.disposition}
    /// Source order, excluding all existing-key collisions. If disposition is
    /// blocked this is a display list, not a partial-apply permission.
    pub fn addable_entries(&self)->impl Iterator<Item=&ImportEntry<'e,'i>> {
        self.entries.iter().filter(|e|e.classification==EntryClassification::Addable)
    }
}
fn inspect(parsed:&LosslessBibliography<'_>,side:ImportSide,cap:usize)->Result<()> {
    if parsed.report().entries.len()>cap{return Err(ImportRefusal::EntryQuota{side,observed:parsed.report().entries.len(),limit:cap});}
    if let Some(d)=parsed.report().diagnostics.iter().find(|d|d.severity==DiagnosticSeverity::Error) {
        return Err(ImportRefusal::Malformed{side,code:d.code.clone(),range:d.anchor.range.clone()});
    }
    let mut seen=BTreeSet::new();let mut duplicates=BTreeSet::new();
    for entry in &parsed.report().entries {
        if entry.key.len()>256||!crate::tex_scan::valid_key(&entry.key){return Err(ImportRefusal::InvalidKey{side,key:entry.key.clone()});}
        if !seen.insert(entry.key.as_str()){duplicates.insert(entry.key.clone());}
    }
    if !duplicates.is_empty(){return Err(ImportRefusal::DuplicateKeys{side,keys:duplicates.into_iter().collect()});}
    if parsed.report().entries.len()!=parsed.entry_spans.len(){return Err(ImportRefusal::ParserBinding);}
    Ok(())
}
fn charge(used:&mut usize,bytes:usize,cap:usize)->Result<()> {
    *used=used.checked_add(bytes).ok_or(ImportRefusal::PreviewQuota)?;
    if *used>cap{Err(ImportRefusal::PreviewQuota)}else{Ok(())}
}
pub fn preview_import<'e,'i>(existing:&LosslessBibliography<'e>,candidate:&'i str)->Result<ImportPreview<'e,'i>> {
    preview_import_with_limits(existing,candidate,ImportPreviewLimits::default())
}
/// Limits only lower fixed ceilings. Input bytes include all trivia/FEFF/CRLF;
/// derived-entry bytes have a separate64KiB ceiling. The complete source is
/// borrowed without normalization. Directive import is explicitly unsupported;
/// opaque macro/#/unknown *field values* remain raw, without interpretation.
pub fn preview_import_with_limits<'e,'i>(existing:&LosslessBibliography<'e>,candidate:&'i str,limits:ImportPreviewLimits)
    ->Result<ImportPreview<'e,'i>> {
    let bytes=limits.max_candidate_bytes.min(MAX_CANDIDATE_BYTES);let count=limits.max_entries.min(MAX_IMPORT_ENTRIES);let output=limits.max_preview_bytes.min(MAX_PREVIEW_BYTES);
    if bytes==0||count==0||output==0{return Err(ImportRefusal::MissingQuota);}
    if candidate.len()>bytes{return Err(ImportRefusal::ByteQuota{side:ImportSide::Candidate,observed:candidate.len(),limit:bytes});}
    if existing.source().len()>crate::MAX_FILE_BYTES{return Err(ImportRefusal::ByteQuota{side:ImportSide::Existing,observed:existing.source().len(),limit:crate::MAX_FILE_BYTES});}
    inspect(existing,ImportSide::Existing,count)?;
    let incoming=parse_bibliography(candidate);inspect(&incoming,ImportSide::Candidate,count)?;
    if incoming.fragments().iter().any(|f|f.kind==FragmentKind::Directive){return Err(ImportRefusal::UnsupportedDirective);}
    if incoming.report().entries.is_empty(){return Err(ImportRefusal::NoCandidateEntries);}
    let target_fragments:Vec<_>=existing.fragments().iter().filter(|f|f.kind==FragmentKind::Entry).collect();
    let incoming_fragments:Vec<_>=incoming.fragments().iter().filter(|f|f.kind==FragmentKind::Entry).collect();
    if target_fragments.len()!=existing.report().entries.len()||incoming_fragments.len()!=incoming.report().entries.len(){return Err(ImportRefusal::ParserBinding);}
    let targets:BTreeMap<_,_>=existing.report().entries.iter().enumerate().map(|(i,e)|(e.key.as_str(),i)).collect();
    let mut entries=Vec::new();let mut used=0usize;let mut disposition=ImportDisposition::AllEntriesAddable;
    for ((entry,spans),fragment) in incoming.report().entries.iter().zip(&incoming.entry_spans).zip(incoming_fragments) {
        let key=&candidate[spans.key.bytes.clone()];
        if key!=entry.key||entry.fields.len()!=spans.fields.len(){return Err(ImportRefusal::ParserBinding);}
        charge(&mut used,fragment.raw.len().saturating_add(key.len()).saturating_add(entry.entry_type.len()),output)?;
        let mut fields=Vec::new();
        for (field,span) in entry.fields.iter().zip(&spans.fields) {
            let name=&candidate[span.name.bytes.clone()];let raw_value=&candidate[span.value.bytes.clone()];
            if name!=field.name||raw_value!=field.raw_value{return Err(ImportRefusal::ParserBinding);}
            charge(&mut used,name.len(),output)?;
            fields.push(ImportField{name,raw_value,name_span:ImportSpan{bytes:span.name.bytes.clone(),utf16:span.name.range.clone()},value_span:ImportSpan{bytes:span.value.bytes.clone(),utf16:span.value.range.clone()}});
        }
        let (classification,target)=if let Some(&i)=targets.get(key) {
            let prior=target_fragments[i];charge(&mut used,prior.raw.len(),output)?;disposition=ImportDisposition::BlockedByExistingKeys;
            (if prior.raw==fragment.raw{EntryClassification::ExistingIdentical}else{EntryClassification::ExistingConflict},Some(ExistingEntry{raw:prior.raw,span:ImportSpan{bytes:prior.bytes.clone(),utf16:existing.report().entries[i].range.clone()}}))
        } else {(EntryClassification::Addable,None)};
        entries.push(ImportEntry{key,entry_type:entry.entry_type.clone(),raw:fragment.raw,span:ImportSpan{bytes:fragment.bytes.clone(),utf16:entry.range.clone()},fields,classification,existing:target});
    }
    Ok(ImportPreview{existing_source:existing.source(),candidate_source:candidate,existing_sha256:existing.digest.clone(),candidate_sha256:incoming.digest,entries,disposition})
}

#[cfg(test)]
#[path = "import_preview_tests.rs"]
mod tests;
