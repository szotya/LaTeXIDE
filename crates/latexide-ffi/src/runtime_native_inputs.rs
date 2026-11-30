#![cfg(target_os = "macos")]
//! Selected native capture on the one Runtime. No compiler launch or Save port.
use super::{Runtime,analysis_capture::RuntimeContext};
use latexide_core::{contracts::{SnapshotLimits,WorkspaceSnapshot},
    services::{security::generation::{HostInputAuthority,HostSnapshot,InputBinding,CapturedInputs,GenerationError as E,CapturePoint},
        vfs::{native_filesystem::{NativeFilesystemProducer,NativeCapture,NativeFileBytes,SelectedCapture,CaptureRevalidation,CaptureFreshness},filesystem::TraversalLimits}}};
use std::{sync::{Arc,Mutex,MutexGuard,TryLockError,Weak,atomic::AtomicBool},path::Path,ops::Deref};
fn lock(owner:&Arc<Mutex<Runtime>>)->Result<MutexGuard<'_,Runtime>,E>{
    owner.try_lock().map_err(|error|match error{TryLockError::WouldBlock|TryLockError::Poisoned(_)=>E::HostUnavailable})
}
fn context(r:&Runtime)->Result<RuntimeContext,E>{RuntimeContext::observe(r).map_err(|_|E::HostUnavailable)}
fn limits(l:&SnapshotLimits)->SnapshotLimits{SnapshotLimits{max_files:l.max_files.min(10),max_file_bytes:l.max_file_bytes.min(1024*1024),max_total_bytes:l.max_total_bytes.min(10*1024*1024)}}
pub(crate) struct RuntimeNativeInputGate{owner:Weak<Mutex<Runtime>>}
/// Non-Clone and non-deserializable. The original native producer/root/names/
/// limits and held file/prefix identities stay inside the sealed P04 capture.
pub(crate) struct RuntimeNativeInputPlan{
    owner:Weak<Mutex<Runtime>>,context:RuntimeContext,retained:WorkspaceSnapshot,
    selected:SelectedCapture,main:String,binding:InputBinding,
}
impl RuntimeNativeInputPlan{
    pub(crate) fn binding(&self)->&InputBinding{&self.binding}
    pub(crate) fn raw_files(&self)->&[NativeFileBytes]{&self.selected.original().raw_files}
    pub(crate) fn selected_paths(&self)->&[String]{self.selected.selected_paths()}
    pub(crate) fn selected_limits(&self)->SnapshotLimits{self.selected.limits()}
    pub(crate) fn editor_revisions(&self)->Vec<(String,Option<u64>)>{self.selected.selected_paths().iter().map(|p|(p.clone(),self.retained.files.iter().find(|f|&f.path==p).and_then(|f|f.revision))).collect()}
}
#[derive(Debug,PartialEq,Eq)]
pub(crate) enum RuntimeNativeRevalidationError{ForeignOwner,StaleHost,Busy,Unavailable,HostRefused(E)}
/// Read-only observation at this check, never a continuous lease/Save/edit grant.
/// In particular P04's Changed fresh observation is not a usable host payload.
#[derive(Debug)]
pub(crate) struct RuntimeNativeRevalidation<'a>{native:CaptureRevalidation<'a>}
impl RuntimeNativeRevalidation<'_>{
    pub(crate) fn original(&self)->&NativeCapture{self.native.original()}
    pub(crate) fn freshness(&self)->&CaptureFreshness{self.native.freshness()}
    pub(crate) fn payload(&self)->Option<&NativeCapture>{
        if matches!(self.native.freshness(),CaptureFreshness::Unchanged){self.native.fresh()}else{None}
    }
}
fn inspection_lock(owner:&Arc<Mutex<Runtime>>)->Result<MutexGuard<'_,Runtime>,RuntimeNativeRevalidationError>{
    owner.try_lock().map_err(|error|match error{
        TryLockError::WouldBlock=>RuntimeNativeRevalidationError::Busy,
        TryLockError::Poisoned(_)=>RuntimeNativeRevalidationError::Unavailable,
    })
}
fn inspection_host(r:&Runtime,p:&RuntimeNativeInputPlan)->Result<(),RuntimeNativeRevalidationError>{
    let ctx=RuntimeContext::observe(r).map_err(|_|RuntimeNativeRevalidationError::StaleHost)?;
    if ctx!=p.context || r.workspace.revalidate_transaction_snapshot(&p.retained).is_err(){return Err(RuntimeNativeRevalidationError::StaleHost);}Ok(())
}
fn inspect_current<'a>(owner:&Arc<Mutex<Runtime>>,p:&'a RuntimeNativeInputPlan)->Result<RuntimeNativeRevalidation<'a>,RuntimeNativeRevalidationError>{
    // Refuse contention/stale authority before IO; native work holds no Runtime
    // guard. Check the same real owner/context/epoch again after bounded IO.
    {let r=inspection_lock(owner)?;inspection_host(&r,p)?;}
    let native=p.selected.revalidate();
    let r=inspection_lock(owner)?;inspection_host(&r,p)?;
    if matches!(native.freshness(),CaptureFreshness::Unchanged){
        let fresh=native.fresh().ok_or(RuntimeNativeRevalidationError::HostRefused(E::SourceChanged))?;
        let snapshot=r.workspace.compiler_inputs_from_native(fresh,&p.main).map_err(RuntimeNativeRevalidationError::HostRefused)?;
        if snapshot.binding()!=&p.binding{return Err(RuntimeNativeRevalidationError::StaleHost);}
    }
    Ok(RuntimeNativeRevalidation{native})
}
fn generation_error(error:RuntimeNativeRevalidationError)->E{match error{
    RuntimeNativeRevalidationError::Busy|RuntimeNativeRevalidationError::Unavailable=>E::HostUnavailable,
    RuntimeNativeRevalidationError::ForeignOwner|RuntimeNativeRevalidationError::StaleHost=>E::StaleHost,
    RuntimeNativeRevalidationError::HostRefused(e)=>e,
}}
struct Authority<'a>{owner:&'a Arc<Mutex<Runtime>>,plan:&'a RuntimeNativeInputPlan}
struct Lease<'a>{_guard:MutexGuard<'a,Runtime>,snapshot:HostSnapshot}
impl Deref for Lease<'_>{type Target=HostSnapshot;fn deref(&self)->&HostSnapshot{&self.snapshot}}
fn check(r:&Runtime,p:&RuntimeNativeInputPlan)->Result<(),E>{
    if context(r)?!=p.context{return Err(E::StaleHost);}
    r.workspace.revalidate_transaction_snapshot(&p.retained).map_err(|_|E::StaleHost)
}
impl HostInputAuthority for Authority<'_>{
    type Lease<'a>=Lease<'a> where Self:'a;
    fn try_lease_current(&self)->Result<Self::Lease<'_>,E>{
        let validation=inspect_current(self.owner,self.plan).map_err(generation_error)?;
        let fresh=validation.payload().ok_or(E::SourceChanged)?;
        let r=lock(self.owner)?;check(&r,self.plan)?;
        let snapshot=r.workspace.compiler_inputs_from_native(fresh,&self.plan.main)?;
        if snapshot.binding()!=&self.plan.binding{return Err(E::StaleHost);}
        Ok(Lease{_guard:r,snapshot})
    }
}
impl RuntimeNativeInputGate{
    pub(crate) fn new(owner:&Arc<Mutex<Runtime>>)->Self{Self{owner:Arc::downgrade(owner)}}
    pub(crate) fn prepare(&self,main:&str,selected:Vec<String>,requested:&SnapshotLimits)->Result<RuntimeNativeInputPlan,E>{
        let owner=self.owner.upgrade().ok_or(E::HostUnavailable)?;
        let (ctx,retained,root)={let r=lock(&owner)?;(context(&r)?,r.workspace.transaction_snapshot().map_err(|_|E::InvalidInput)?,r.workspace.root().to_owned())};
        let limits=limits(requested);let producer=NativeFilesystemProducer::new(root,selected,TraversalLimits::default()).map_err(|_|E::InvalidInput)?;
        let selected=producer.capture_selected(&limits).map_err(|_|E::SourceChanged)?;
        let binding={let r=lock(&owner)?;if context(&r)?!=ctx{return Err(E::StaleHost);}
            r.workspace.revalidate_transaction_snapshot(&retained).map_err(|_|E::StaleHost)?;
            r.workspace.compiler_inputs_from_native(selected.original(),main)?.binding().clone()};
        Ok(RuntimeNativeInputPlan{owner:self.owner.clone(),context:ctx,retained,selected,main:main.into(),binding})
    }
    pub(crate) fn revalidate_selected<'a>(&self,p:&'a RuntimeNativeInputPlan)->Result<RuntimeNativeRevalidation<'a>,RuntimeNativeRevalidationError>{
        if !Weak::ptr_eq(&self.owner,&p.owner){return Err(RuntimeNativeRevalidationError::ForeignOwner);}
        let owner=self.owner.upgrade().ok_or(RuntimeNativeRevalidationError::Unavailable)?;inspect_current(&owner,p)
    }
    pub(crate) fn revalidate(&self,p:&RuntimeNativeInputPlan)->Result<(),E>{
        let validation=self.revalidate_selected(p).map_err(generation_error)?;
        validation.payload().ok_or(E::SourceChanged)?;Ok(())
    }
    pub(crate) fn capture(&self,p:&RuntimeNativeInputPlan,directory:&Path,cancel:&AtomicBool)->Result<CapturedInputs,E>{
        if !Weak::ptr_eq(&self.owner,&p.owner){return Err(E::StaleHost);}
        let owner=self.owner.upgrade().ok_or(E::HostUnavailable)?;let a=Authority{owner:&owner,plan:p};
        CapturedInputs::capture(&a,&p.binding,directory,cancel)
    }
    /// Reuse Core's existing observer phases for own deterministic transitions.
    pub(crate) fn capture_observed(&self,p:&RuntimeNativeInputPlan,directory:&Path,cancel:&AtomicBool,observer:&mut dyn FnMut(CapturePoint))->Result<CapturedInputs,E>{
        if !Weak::ptr_eq(&self.owner,&p.owner){return Err(E::StaleHost);}
        let owner=self.owner.upgrade().ok_or(E::HostUnavailable)?;let a=Authority{owner:&owner,plan:p};
        CapturedInputs::capture_with_observer(&a,&p.binding,directory,cancel,observer)
    }
}
