//! A range consumer of the existing current-section and literal search provider.
use super::{NavigationService,workspace_adapter::{self as api,AdapterError,
    CapturedWorkspaceSnapshot,CurrentSection,OutlineError,OutlineKind,
    OutlineTitle,UnsupportedTitle,WorkspaceControl,WorkspaceOutline}};
use crate::Workspace;
use latexide_contracts::{SnapshotLimits,SourceAnchor,Utf16Range,
    navigation::{SearchError,SearchHit,SearchQuery}};

#[derive(Debug,Clone,PartialEq)]
pub enum SectionSearchError {Outline(OutlineError),Search(SearchError),Anchor(AdapterError),InvalidWindow}

/// All source data belongs to this one existing immutable capture. The result
/// does not authorize edits or retain another Workspace/document model.
#[derive(Debug,PartialEq)]
pub struct CurrentSectionSearch<'a> {
    pub section: CurrentSection<'a>,
    pub body: SourceAnchor,
    pub hits: Vec<SearchHit>,
    captured: &'a CapturedWorkspaceSnapshot,
}
impl CurrentSectionSearch<'_> {
    pub fn captured(&self)->&CapturedWorkspaceSnapshot {self.captured}
}
fn level(kind:OutlineKind)->Option<u8> {
    match kind {OutlineKind::Section=>Some(1),OutlineKind::Subsection=>Some(2),
        OutlineKind::Subsubsection=>Some(3),OutlineKind::Label=>None}
}
pub(super) fn search<'a>(workspace:&mut Workspace,control:&WorkspaceControl<'_>,
    limits:&SnapshotLimits,outline:&'a WorkspaceOutline,path:&str,
    caret:u32,needle:&str,max_hits:u32)->Result<Option<CurrentSectionSearch<'a>>,SectionSearchError> {
    let selected=api::current_outline_section(workspace,control,limits,outline,path,caret)
        .map_err(SectionSearchError::Outline)?;
    if needle.len()>super::MAX_QUERY_BYTES || max_hits==0 || max_hits>super::MAX_RESULTS {
        return Err(SectionSearchError::Search(SearchError::Quota));
    }
    let Some(section)=selected else {return Ok(None)};
    let captured=outline.captured();let snapshot=captured.snapshot();
    let file=snapshot.files.iter().find(|f|f.path==path).ok_or(SectionSearchError::InvalidWindow)?;
    let text=file.text().map_err(|_|SectionSearchError::InvalidWindow)?;
    let heading=section.current;
    let content_start=api::byte_at(text,heading.anchor.range.start).ok_or(SectionSearchError::InvalidWindow)?;
    let content_end_units=heading.anchor.range.start.checked_add(heading.anchor.range.length).ok_or(SectionSearchError::InvalidWindow)?;
    let content_end=api::byte_at(text,content_end_units).ok_or(SectionSearchError::InvalidWindow)?;
    // Consume only the existing exact content anchor and its known outer brace.
    // Missing/unsupported argument syntax cannot silently become a guessed body.
    if content_start==0 || text.as_bytes()[content_start-1]!=b'{' || text.as_bytes().get(content_end)!=Some(&b'}') {
        return Err(SectionSearchError::InvalidWindow);
    }
    let start=content_end_units.checked_add(1).ok_or(SectionSearchError::InvalidWindow)?;
    let current_level=level(heading.kind).ok_or(SectionSearchError::InvalidWindow)?;
    let mut end=u32::try_from(text.encode_utf16().count()).map_err(|_|SectionSearchError::InvalidWindow)?;
    for item in outline.items().iter().skip(section.index+1) {
        if item.path==path && level(item.kind).is_some_and(|n|n<=current_level) {
            if item.title == OutlineTitle::Unsupported(UnsupportedTitle::RedefinedCommand) {
                return Err(SectionSearchError::InvalidWindow);
            }
            item.command_anchor.validate_in(snapshot).map_err(|_|SectionSearchError::InvalidWindow)?;
            end=item.command_anchor.range.start;break;
        }
    }
    let (frontier,complete)=outline.scan_frontier(path).ok_or(SectionSearchError::InvalidWindow)?;
    if !complete && end>frontier { return Err(SectionSearchError::InvalidWindow); }
    if complete { end=end.min(frontier); }
    let length=end.checked_sub(start).ok_or(SectionSearchError::InvalidWindow)?;
    let start_byte=api::byte_at(text,start).ok_or(SectionSearchError::InvalidWindow)?;
    let prefix=&text[..start_byte];
    let body=SourceAnchor{document_id:file.path.clone(),revision:file.revision,
        content_sha256:file.content_sha256.clone(),
        line:prefix.bytes().filter(|b|*b==b'\n').count() as u32,
        character:prefix.rsplit('\n').next().unwrap_or("").encode_utf16().count() as u32,
        range:Utf16Range{start,length}};
    body.validate_in(snapshot).map_err(|_|SectionSearchError::InvalidWindow)?;
    let service=NavigationService::new(limits.clone());
    let page=service.search_scoped(snapshot,SearchQuery{text:needle.to_owned(),regex:false,
        case_sensitive:true,cursor:None,max_results:max_hits},Some(&body))
        .map_err(SectionSearchError::Search)?;
    if page.next_cursor.is_some() {return Err(SectionSearchError::Search(SearchError::Quota));}
    if page.snapshot_id!=snapshot.id || page.hits.len()>max_hits as usize {
        return Err(SectionSearchError::InvalidWindow);
    }
    // Existing public anchor revalidation checks the whole capture again after
    // provider work, including changes in other files. Empty body anchors are valid.
    api::revalidate_analysis_anchor(workspace,control,limits,captured,&body)
        .map_err(SectionSearchError::Anchor)?;
    for hit in &page.hits {
        let hit_end=hit.anchor.range.start.checked_add(hit.anchor.range.length).ok_or(SectionSearchError::InvalidWindow)?;
        if hit.anchor.document_id!=path || hit.anchor.range.length==0
            || hit.anchor.range.start<start || hit_end>end || hit.preview.len()>super::MAX_PREVIEW_BYTES {
            return Err(SectionSearchError::InvalidWindow);
        }
        hit.anchor.validate_in(snapshot).map_err(|_|SectionSearchError::InvalidWindow)?;
    }
    Ok(Some(CurrentSectionSearch{section,body,hits:page.hits,captured}))
}
