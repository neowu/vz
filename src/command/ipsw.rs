use std::sync::mpsc::channel;

use block2::StackBlock;
use clap::Args;
use objc2_foundation::NSError;
use objc2_virtualization::VZMacOSRestoreImage;

#[derive(Args)]
pub struct Ipsw;

impl Ipsw {
    pub fn execute() {
        let (tx, rx) = channel();
        let block = StackBlock::new(move |image: *mut VZMacOSRestoreImage, err: *mut NSError| {
            assert!(err.is_null(), "failed to fetch macos image, err={}", unsafe { (*err).localizedDescription() });
            let url = unsafe { (*image).URL().absoluteString().expect("value must be valid") };
            tx.send(url).expect("failed to send value");
        });
        unsafe {
            VZMacOSRestoreImage::fetchLatestSupportedWithCompletionHandler(&block);
        };
        let url = rx.recv().expect("failed to receive value");
        println!("{url}");
    }
}
