//! Diagnóstico de memória: com `AVELOG_MEM=1` o app imprime, a cada 2 s, o
//! quanto ocupa (`rss`, pico e `footprint`, a medida do Monitor de Atividade).
//!
//! Fica desligado por padrão: a variável é lida uma única vez (`src/flags.rs`) e
//! o resto do app não paga nada além de uma checagem de `bool`.

use std::sync::atomic::{AtomicU64, Ordering};

/// Quadros desenhados desde que o app abriu (só importa com `AVELOG_MEM`).
static FRAMES: AtomicU64 = AtomicU64::new(0);

/// Conta um quadro desenhado (custa um incremento atômico).
pub fn frame() {
    FRAMES.fetch_add(1, Ordering::Relaxed);
}

/// Imprime uma linha com o consumo atual do processo.
pub fn report(tag: &str) {
    let (rss, peak, phy) = usage();
    eprintln!(
        "[avelog] mem {tag} rss={:.1}MB pico={:.1}MB footprint={:.1}MB quadros={}",
        rss as f64 / 1_048_576.0,
        peak as f64 / 1_048_576.0,
        phy as f64 / 1_048_576.0,
        FRAMES.load(Ordering::Relaxed),
    );
}

/// Com `AVELOG_MEM=1`, mede ao abrir e depois a cada 2 s enquanto o app viver.
/// Sem a variável não cria nada: a função volta na hora.
pub fn watch() {
    if !crate::flags::mem() {
        return;
    }
    report("abrindo");
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(2));
            report("em uso");
        }
    });
}

/// (residente, pico do residente, footprint físico) em bytes; 0 sem medição.
#[cfg(target_os = "macos")]
pub fn usage() -> (u64, u64, u64) {
    const MACH_TASK_BASIC_INFO: u32 = 20;
    const TASK_VM_INFO: u32 = 22;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct BasicInfo {
        virtual_size: u64,
        resident_size: u64,
        resident_size_max: u64,
        user_time: [u32; 2],
        system_time: [u32; 2],
        policy: i32,
        suspend_count: i32,
    }

    // Prefixo de `task_vm_info_data_t` (mach/task_info.h) até `phys_footprint`.
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct VmInfo {
        virtual_size: u64,
        region_count: i32,
        page_size: i32,
        resident_size: u64,
        resident_size_peak: u64,
        device: u64,
        device_peak: u64,
        internal: u64,
        internal_peak: u64,
        external: u64,
        external_peak: u64,
        reusable: u64,
        reusable_peak: u64,
        purgeable_volatile_pmap: u64,
        purgeable_volatile_resident: u64,
        purgeable_volatile_virtual: u64,
        compressed: u64,
        compressed_peak: u64,
        compressed_lifetime: u64,
        phys_footprint: u64,
    }

    unsafe extern "C" {
        static mach_task_self_: u32;
        fn task_info(task: u32, flavor: u32, info: *mut u32, count: *mut u32) -> i32;
    }

    let mut basic = BasicInfo::default();
    let mut count = (std::mem::size_of::<BasicInfo>() / std::mem::size_of::<u32>()) as u32;
    // SAFETY: `basic`/`vm` são `repr(C)` com o prefixo exato das structs do
    // mach; `count` diz quantos `u32` cabem, e o kernel nunca escreve além.
    let basic_ok = unsafe {
        task_info(
            mach_task_self_,
            MACH_TASK_BASIC_INFO,
            &mut basic as *mut BasicInfo as *mut u32,
            &mut count,
        )
    } == 0;
    let mut vm = VmInfo::default();
    let mut count = (std::mem::size_of::<VmInfo>() / std::mem::size_of::<u32>()) as u32;
    let vm_ok = unsafe {
        task_info(
            mach_task_self_,
            TASK_VM_INFO,
            &mut vm as *mut VmInfo as *mut u32,
            &mut count,
        )
    } == 0;
    let rss = if basic_ok { basic.resident_size } else { 0 };
    let peak = if basic_ok { basic.resident_size_max } else { 0 };
    let phys = if vm_ok { vm.phys_footprint } else { 0 };
    (rss, peak, phys)
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn usage() -> (u64, u64, u64) {
    let resident = std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|statm| statm.split_whitespace().nth(1)?.parse::<u64>().ok())
        .map(|pages| pages * 4096)
        .unwrap_or(0);
    (resident, resident, resident)
}

#[cfg(not(unix))]
pub fn usage() -> (u64, u64, u64) {
    (0, 0, 0)
}
