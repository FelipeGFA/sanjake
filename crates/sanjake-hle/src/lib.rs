//! Our implementation of the Xbox system API surface.
//!
//! A title imports from three kinds of DLLs, and each gets its own policy:
//!
//! | kind | examples | handled by |
//! |------|----------|------------|
//! | Windows API sets the console shares with PC | `api-ms-win-core-synch-*`, `ws2_32.dll` | host pass-through, overridden here where console behaviour differs (paths, memory) |
//! | console-only system APIs | `xgameruntime.dll`, `xmem.dll`, `d3d12_xs.dll` | implemented here, in [`modules`] |
//! | anything else | | an unimplemented-import stub from the loader |
//!
//! Resolution order for every import: an implementation in [`modules`],
//! then the host if [`HostPolicy`] allows that DLL, then `Missing`.

/// Asserts a struct's size and field offsets against the Xbox console ABI.
#[cfg(test)]
macro_rules! assert_layout {
    ($t:ty, $size:expr, { $($field:ident: $offset:expr),* $(,)? }) => {{
        assert_eq!(::core::mem::size_of::<$t>(), $size, "size of {}", stringify!($t));
        $(
            assert_eq!(
                ::core::mem::offset_of!($t, $field),
                $offset,
                "{}.{}",
                stringify!($t),
                stringify!($field)
            );
        )*
    }};
}

pub mod firstperson;
mod host;
pub mod joinwake;
pub mod modules;
pub mod mousehook;
pub mod natives;
pub mod inputnames;
pub mod population;
mod registry;
pub mod rainrange;
pub mod runtime;
pub mod mapmouse;
pub mod settings;
pub mod speeddrop;
pub mod vehicle;

pub use host::HostPolicy;
pub use registry::{HleExport, HleModule, registry};
pub use sanjake_gpu::bvh;
pub use sanjake_gpu::fence::wait_for_change;
pub use sanjake_gpu::cardmem;
pub use sanjake_gpu::sysreport;
pub use sanjake_gpu::cardzones;
pub use sanjake_gpu::dlss;
pub use sanjake_gpu::dlssfg;
pub use sanjake_gpu::rr;
pub use sanjake_gpu::ffx;
pub use sanjake_gpu::fsr;
pub use sanjake_gpu::xess;
pub use sanjake_gpu::xefg;
pub use sanjake_gpu::sharpen;
pub use sanjake_gpu::console;
pub use sanjake_gpu::copyback;
pub use sanjake_gpu::descriptor::translate_as_host;
pub use sanjake_gpu::reflex;
pub use sanjake_gpu::antilag;
pub use sanjake_gpu::nvprofile;
pub use modules::xmem::alias_pool_pages;
pub use sanjake_gpu::title_wc_heap;
pub use sanjake_gpu::wcdemand;
pub use sanjake_gpu::descriptor::view_slot_freed;
pub use sanjake_gpu::descriptor::view_slot_freeing;
pub use sanjake_gpu::heapfeed;
pub use sanjake_gpu::mips;
pub use sanjake_gpu::slotfree;
#[cfg(feature = "diagnostics")]
pub use sanjake_gpu::tableslots;
pub use sanjake_gpu::rootsize;
pub use sanjake_gpu::pager;
pub use sanjake_gpu::pieces;
pub use sanjake_gpu::streamed;
pub use sanjake_gpu::tablefill;
pub use sanjake_gpu::list::thin_drain;
pub use sanjake_gpu::texevents;
pub use sanjake_gpu::fence::wait_on_address;
pub use sanjake_gpu::wcheap;

use sanjake_loader::{ImportResolver, Provenance, Resolution};
use sanjake_pe::ImportSymbol;

/// Resolves a title's imports against our runtime and the host.
#[derive(Debug, Default)]
pub struct HleResolver {
    pub host: HostPolicy,
}

impl HleResolver {
    pub fn new(host: HostPolicy) -> Self {
        HleResolver { host }
    }

    /// Where an import would come from, without binding anything.
    pub fn classify(&self, dll: &str, symbol: &ImportSymbol) -> Option<Provenance> {
        match self.resolve(dll, symbol) {
            Resolution::Found { provenance, .. } => Some(provenance),
            Resolution::Missing => None,
        }
    }
}

impl ImportResolver for HleResolver {
    fn resolve(&self, dll: &str, symbol: &ImportSymbol) -> Resolution {
        // Ordinal imports look up `#n`.
        if let Some(address) = registry::lookup(dll, &symbol.to_string()) {
            return Resolution::Found {
                address,
                provenance: Provenance::Hle,
            };
        }
        match self.host.resolve(dll, symbol) {
            Some(address) => Resolution::Found {
                address,
                provenance: Provenance::Host,
            },
            None => Resolution::Missing,
        }
    }
}
