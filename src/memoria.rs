//! LA MEMORIA CHE NON SERVE PIU' torna a Windows, invece di restare da parte per dopo.
#[cfg(windows)]
use windows::Win32::System::Memory::{HeapOptimizeResources, HeapSetInformation};

/// Sul Mac non serve: `MallocSpaceEfficient` la rende gia' da solo, e misurato non cambia niente.
#[cfg(not(windows))]
pub fn rendi() {}

/// Quella liberata e tenuta da parte, in tutto il processo. Costa meno di un millesimo di secondo.
#[cfg(windows)]
pub fn rendi() {
    // HEAP_OPTIMIZE_RESOURCES_INFORMATION: la versione e nessuna opzione
    let come = [1u32, 0];
    // SAFETY: senza un manico vale per tutti; `come` vale per tutta la chiamata. Se Windows dice di no, non cambia niente.
    unsafe { let _ = HeapSetInformation(None, HeapOptimizeResources, Some(&come as *const _ as *const _), size_of_val(&come)); }
}
