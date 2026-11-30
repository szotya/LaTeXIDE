//! One canonical six-command view for menu, palette and toolbar consumers.
//!
//! The trusted host supplies a single immutable capability/focus observation.
//! Resolution performs no I/O, Save, history operation or RequestBuild. A state
//! shown as enabled is not an execution permit: the existing Runtime must still
//! validate its genuine owner, revision, composition and operation at dispatch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandId { Save, Undo, Redo, Build, Cancel, Find }

impl CommandId {
    pub const ALL: [Self; 6] = [Self::Save, Self::Undo, Self::Redo, Self::Build, Self::Cancel, Self::Find];
    pub const fn as_str(self) -> &'static str {
        match self { Self::Save=>"save", Self::Undo=>"undo", Self::Redo=>"redo", Self::Build=>"build", Self::Cancel=>"cancel", Self::Find=>"find" }
    }
    const fn index(self) -> usize {
        match self { Self::Save=>0, Self::Undo=>1, Self::Redo=>2, Self::Build=>3, Self::Cancel=>4, Self::Find=>5 }
    }
    pub fn parse(id: &str) -> Result<Self, RegistryError> {
        Self::ALL.into_iter().find(|value| value.as_str()==id).ok_or(RegistryError::UnknownId)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandAction { SaveDirtyDocuments, Undo, Redo, RequestBuild, CancelBuild, FindInEditor }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusScope { Workspace, SourceEditor }
/// Semantic binding only; native layout/modifier routing remains with its owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyBinding { pub key: char, pub primary: bool, pub shift: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDefinition {
    pub id: CommandId,
    pub title: &'static str,
    pub action: CommandAction,
    pub focus_scope: FocusScope,
    pub binding: Option<KeyBinding>,
}

const fn key(key: char, shift: bool) -> Option<KeyBinding> { Some(KeyBinding {key,primary:true,shift}) }
const DEFINITIONS: [CommandDefinition; 6] = [
    CommandDefinition {id:CommandId::Save,title:"Összes dokumentum mentése",action:CommandAction::SaveDirtyDocuments,focus_scope:FocusScope::Workspace,binding:key('s',false)},
    CommandDefinition {id:CommandId::Undo,title:"Visszavonás",action:CommandAction::Undo,focus_scope:FocusScope::SourceEditor,binding:key('z',false)},
    CommandDefinition {id:CommandId::Redo,title:"Újra",action:CommandAction::Redo,focus_scope:FocusScope::SourceEditor,binding:key('z',true)},
    CommandDefinition {id:CommandId::Build,title:"LaTeX fordítása",action:CommandAction::RequestBuild,focus_scope:FocusScope::Workspace,binding:key('b',false)},
    CommandDefinition {id:CommandId::Cancel,title:"Leállítás",action:CommandAction::CancelBuild,focus_scope:FocusScope::Workspace,binding:None},
    CommandDefinition {id:CommandId::Find,title:"Keresés az aktuális fájlban",action:CommandAction::FindInEditor,focus_scope:FocusScope::SourceEditor,binding:key('f',false)},
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability { Unsupported, Unavailable, Available }
impl Capability {
    /// Unknown/unsupported is never inferred available from another flag.
    pub const fn from_supported(supported: bool, available: bool) -> Self {
        if !supported { Self::Unsupported } else if available { Self::Available } else { Self::Unavailable }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandCapabilities([Capability; 6]);
impl CommandCapabilities {
    pub const fn new(values: [Capability; 6]) -> Self { Self(values) }
    pub const fn get(self, id: CommandId) -> Capability { self.0[id.index()] }
}
impl Default for CommandCapabilities {
    fn default() -> Self { Self([Capability::Unsupported; 6]) }
}

/// Presentation observation identity, not a Session token or authentication DTO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeIdentity { pub owner: u64, pub generation: u64 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusTarget {
    Workspace(RuntimeIdentity), SourceEditor(RuntimeIdentity),
    /// Native prompt/search history must never fall through into Core history.
    OtherTextInput(RuntimeIdentity), None, Foreign,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildPhase { Idle, Queued, Running, CancelRequested }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeCommandState {
    pub identity: RuntimeIdentity,
    pub workspace_open: bool,
    pub has_active_document: bool,
    pub has_dirty_documents: bool,
    pub compiler_configured: bool,
    pub busy: bool,
    pub build_phase: BuildPhase,
    pub has_build_operation: bool,
    pub capabilities: CommandCapabilities,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandSnapshot {
    pub runtime: RuntimeCommandState,
    pub focus: FocusTarget,
    pub composition_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisabledReason {
    Unsupported, NoWorkspace, NoFocus, ForeignFocus, Composition, Busy,
    CapabilityUnavailable, NoActiveDocument, NeedsSave, CompilerNotConfigured, NoActiveBuild,
}
impl DisabledReason {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unsupported=>"unsupported",Self::NoWorkspace=>"no_workspace",Self::NoFocus=>"no_focus",
            Self::ForeignFocus=>"foreign_focus",Self::Composition=>"composition",Self::Busy=>"busy",
            Self::CapabilityUnavailable=>"capability_unavailable",Self::NoActiveDocument=>"no_active_document",
            Self::NeedsSave=>"needs_save",Self::CompilerNotConfigured=>"compiler_not_configured",Self::NoActiveBuild=>"no_active_build",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability { Enabled, Disabled(DisabledReason) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandState { pub definition: CommandDefinition, pub availability: Availability }
impl CommandState {
    pub const fn is_enabled(self) -> bool { matches!(self.availability, Availability::Enabled) }
    pub const fn disabled_reason(self) -> Option<DisabledReason> {
        match self.availability { Availability::Enabled=>None,Availability::Disabled(reason)=>Some(reason) }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryError { UnknownId, DuplicateId(CommandId), InvalidDefinition(CommandId) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRegistry { definitions: [CommandDefinition; 6] }
impl Default for CommandRegistry {
    fn default() -> Self { Self { definitions: DEFINITIONS } }
}
impl CommandRegistry {
    /// Validate the bounded catalogue, reject duplicates before any overwrite,
    /// and keep canonical order even if a consumer supplies reordered entries.
    pub fn new(definitions: [CommandDefinition; 6]) -> Result<Self, RegistryError> {
        let mut seen = [false; 6];
        let mut ordered = DEFINITIONS;
        for definition in definitions {
            let index = definition.id.index();
            if seen[index] { return Err(RegistryError::DuplicateId(definition.id)); }
            if definition != DEFINITIONS[index] { return Err(RegistryError::InvalidDefinition(definition.id)); }
            seen[index] = true;
            ordered[index] = definition;
        }
        Ok(Self { definitions: ordered })
    }
    pub fn definitions(&self) -> &[CommandDefinition; 6] { &self.definitions }
    pub fn resolve_id(&self, id: &str, snapshot: &CommandSnapshot) -> Result<CommandState, RegistryError> {
        Ok(self.resolve(CommandId::parse(id)?, snapshot))
    }
    /// A single canonical result is shared by every presentation consumer.
    pub fn resolve_all(&self, snapshot: &CommandSnapshot) -> [CommandState; 6] {
        CommandId::ALL.map(|id| self.resolve(id, snapshot))
    }
    pub fn resolve(&self, id: CommandId, snapshot: &CommandSnapshot) -> CommandState {
        let definition = self.definitions[id.index()];
        let reason = disabled_reason(definition, snapshot);
        CommandState { definition, availability: reason.map_or(Availability::Enabled, Availability::Disabled) }
    }
}

/// Deterministic refusal precedence; no boolean "true if unknown" fallback.
fn disabled_reason(definition: CommandDefinition, state: &CommandSnapshot) -> Option<DisabledReason> {
    let runtime = &state.runtime;
    let capability = runtime.capabilities.get(definition.id);
    if capability == Capability::Unsupported { return Some(DisabledReason::Unsupported); }
    if !runtime.workspace_open { return Some(DisabledReason::NoWorkspace); }
    let (identity, editor) = match state.focus {
        FocusTarget::None => return Some(DisabledReason::NoFocus),
        FocusTarget::Foreign => return Some(DisabledReason::ForeignFocus),
        FocusTarget::SourceEditor(identity) => (identity, true),
        FocusTarget::Workspace(identity) | FocusTarget::OtherTextInput(identity) => (identity, false),
    };
    if identity != runtime.identity || (definition.focus_scope == FocusScope::SourceEditor && !editor) {
        return Some(DisabledReason::ForeignFocus);
    }
    if state.composition_active && definition.id != CommandId::Cancel { return Some(DisabledReason::Composition); }
    if runtime.busy { return Some(DisabledReason::Busy); }
    if capability != Capability::Available { return Some(DisabledReason::CapabilityUnavailable); }
    match definition.id {
        CommandId::Undo | CommandId::Redo | CommandId::Find if !runtime.has_active_document => Some(DisabledReason::NoActiveDocument),
        CommandId::Build if runtime.build_phase != BuildPhase::Idle => Some(DisabledReason::Busy),
        // Preserve raw RequestBuild's dirty-document refusal; never plan Save+Build.
        CommandId::Build if runtime.has_dirty_documents => Some(DisabledReason::NeedsSave),
        CommandId::Build if !runtime.compiler_configured => Some(DisabledReason::CompilerNotConfigured),
        CommandId::Cancel if runtime.build_phase == BuildPhase::CancelRequested => Some(DisabledReason::Busy),
        CommandId::Cancel if !runtime.has_build_operation || !matches!(runtime.build_phase, BuildPhase::Queued | BuildPhase::Running) => Some(DisabledReason::NoActiveBuild),
        _ => None,
    }
}
