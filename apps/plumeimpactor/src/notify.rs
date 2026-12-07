pub(crate) fn notify(body: &str) {
    #[cfg(target_os = "macos")]
    {
        present_while_active();
        clear_delivered();
    }

    notify_rust::Notification::new()
        .summary(crate::APP_NAME)
        .body(body)
        .show()
        .ok();
}

#[cfg(target_os = "macos")]
fn present_while_active() {
    use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
    use objc2::{ffi, sel};

    extern "C-unwind" fn should_present(
        _delegate: &AnyObject,
        _cmd: Sel,
        _center: &AnyObject,
        _notification: &AnyObject,
    ) -> Bool {
        Bool::YES
    }

    static ADD_METHOD: std::sync::Once = std::sync::Once::new();
    ADD_METHOD.call_once(|| {
        let Some(class) = AnyClass::get(c"NotificationCenterDelegate") else {
            log::warn!("Notification delegate not found; banners may be hidden while active");
            return;
        };
        let types = if cfg!(target_arch = "aarch64") {
            c"B@:@@"
        } else {
            c"c@:@@"
        };

        unsafe {
            let imp: Imp = std::mem::transmute(
                should_present
                    as extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &AnyObject) -> Bool,
            );
            ffi::class_addMethod(
                std::ptr::from_ref(class).cast_mut(),
                sel!(userNotificationCenter:shouldPresentNotification:),
                imp,
                types.as_ptr(),
            );
        }
    });
}

#[cfg(target_os = "macos")]
fn clear_delivered() {
    use objc2::{msg_send, runtime::AnyClass, runtime::AnyObject};

    let Some(class) = AnyClass::get(c"NSUserNotificationCenter") else {
        return;
    };

    unsafe {
        let center: *mut AnyObject = msg_send![class, defaultUserNotificationCenter];
        let _: () = msg_send![center, removeAllDeliveredNotifications];
    }
}
