use std::process;
use std::time::Duration;

use block2::StackBlock;
use dispatch2::DispatchQueue;
use dispatch2::DispatchTime;
use dispatch2::MainThreadBound;
use dispatch2::run_on_main;
use objc2::rc::Retained;
use objc2_foundation::NSError;
use objc2_virtualization::VZVirtualMachine;
use tracing::error;
use tracing::info;
use tracing::info_span;

pub(crate) mod gui_delegate;
pub(crate) mod linux;
pub(crate) mod mac_os;
pub(crate) mod mac_os_installer;
pub(crate) mod vm_delegate;

pub(crate) fn start_vm(vm: &MainThreadBound<Retained<VZVirtualMachine>>) {
    run_on_main(|marker| {
        info!("start vm");
        let vm = vm.get(marker);
        let block = &StackBlock::new(|err: *mut NSError| {
            if err.is_null() {
                info!("vm started");
            } else {
                error!("vm failed to start, err={}", unsafe { (*err).localizedDescription() });
                process::exit(1);
            }
        });
        unsafe {
            vm.startWithCompletionHandler(block);
        }
    });
}

pub(crate) fn stop_vm(name: &str, vm: &MainThreadBound<Retained<VZVirtualMachine>>) {
    run_on_main(|marker| {
        let span = info_span!("stop_vm", name, pid = process::id());
        let _enter = span.enter();
        info!("stop vm");
        if request_stop_vm(vm.get(marker)) {
            let timeout = DispatchTime::try_from(Duration::from_secs(15)).expect("value must be valid");
            let result = DispatchQueue::main().after(timeout, || force_stop_vm(vm));
            if let Err(err) = result {
                error!("failed to queue force_stop_vm, err={err:?}");
            }
        } else {
            force_stop_vm(vm);
        }
    });
}

fn request_stop_vm(vm: &Retained<VZVirtualMachine>) -> bool {
    if unsafe { vm.canRequestStop() } {
        info!("request vm to stop");
        if let Err(err) = unsafe { vm.requestStopWithError() } {
            error!("failed to request vm to stop, err={}", err.localizedDescription());
            process::exit(1);
        }
        return true;
    }
    false
}

fn force_stop_vm(vm: &MainThreadBound<Retained<VZVirtualMachine>>) {
    run_on_main(|marker| {
        info!("force to stop vm");
        let vm = vm.get(marker);
        if unsafe { vm.canStop() } {
            let block = &StackBlock::new(|err: *mut NSError| {
                if err.is_null() {
                    info!("vm stopped");
                    process::exit(0);
                } else {
                    error!("vm failed to stop, err={}", unsafe { (*err).localizedDescription() });
                    process::exit(1);
                }
            });
            unsafe {
                vm.stopWithCompletionHandler(block);
            }
        } else {
            process::exit(1);
        }
    });
}
