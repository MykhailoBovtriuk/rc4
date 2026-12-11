use std::collections::HashMap;
use std::process::Command;
use std::sync::Mutex;

use objc2::AllocAnyThread;
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::{
    NSApplicationActivationPolicy, NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation,
    NSDeviceRGBColorSpace, NSGraphicsContext, NSRunningApplication, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
use rc4_platform::PlatformError;
use rc4_proto::{ActiveApp, AppInfo};

use crate::kind::app_kind;
use crate::nowplaying::run_with_timeout;

const ICON_PX: isize = 64;

pub fn icon_url(app_id: &str) -> String {
    format!("/icons/{app_id}.png")
}

fn bundle_id(app: &NSRunningApplication) -> Option<String> {
    app.bundleIdentifier().map(|s| s.to_string())
}

fn name(app: &NSRunningApplication, fallback: &str) -> String {
    app.localizedName()
        .map_or_else(|| fallback.to_string(), |s| s.to_string())
}

pub fn list() -> Vec<AppInfo> {
    autoreleasepool(|_| {
        let workspace = NSWorkspace::sharedWorkspace();
        let front = workspace.frontmostApplication().and_then(|a| bundle_id(&a));
        let mut out: Vec<AppInfo> = workspace
            .runningApplications()
            .iter()
            .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .filter_map(|a| {
                let id = bundle_id(&a)?;
                Some(AppInfo {
                    name: name(&a, &id),
                    icon_url: Some(icon_url(&id)),
                    active: front.as_deref() == Some(id.as_str()),
                    kind: app_kind(&id),
                    app_id: id,
                })
            })
            .collect();
        out.dedup_by(|a, b| a.app_id == b.app_id);
        out
    })
}

pub fn frontmost() -> Option<ActiveApp> {
    autoreleasepool(|_| {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let id = bundle_id(&app)?;
        Some(ActiveApp {
            name: name(&app, &id),
            kind: app_kind(&id),
            actions: crate::menu::edit_actions(app.processIdentifier()),
            app_id: id,
        })
    })
}

fn find(app_id: &str) -> Option<Retained<NSRunningApplication>> {
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(app_id))
        .iter()
        .next()
}

fn not_running(app_id: &str) -> PlatformError {
    PlatformError::Internal(format!("app `{app_id}` is not running"))
}

/// `activateWithOptions` from a background process is refused by cooperative
/// activation (macOS 14+) while still returning true; `LaunchServices` is not.
pub fn activate(app_id: &str) -> Result<(), PlatformError> {
    autoreleasepool(|_| find(app_id).map(|_| ()).ok_or_else(|| not_running(app_id)))?;
    run_with_timeout(Command::new("/usr/bin/open").args(["-b", app_id]))
        .map(|_| ())
        .ok_or_else(|| PlatformError::Internal(format!("could not activate `{app_id}`")))
}

pub fn quit(app_id: &str) -> Result<(), PlatformError> {
    autoreleasepool(|_| {
        let app = find(app_id).ok_or_else(|| not_running(app_id))?;
        app.terminate();
        Ok(())
    })
}

#[derive(Default)]
pub struct IconCache(Mutex<HashMap<String, Option<Vec<u8>>>>);

impl IconCache {
    pub fn get(&self, app_id: &str) -> Option<Vec<u8>> {
        let mut map = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(hit) = map.get(app_id) {
            return hit.clone();
        }
        let png = render_icon(app_id);
        if png.is_some() || find(app_id).is_some() {
            map.insert(app_id.to_string(), png.clone());
        }
        png
    }
}

fn render_icon(app_id: &str) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let image = find(app_id)?.icon()?;
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                ICON_PX,
                ICON_PX,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        rep.setSize(NSSize::new(ICON_PX as f64, ICON_PX as f64));
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        image.drawInRect_fromRect_operation_fraction(
            NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(ICON_PX as f64, ICON_PX as f64),
            ),
            NSRect::ZERO,
            NSCompositingOperation::Copy,
            1.0,
        );
        context.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        let data = unsafe {
            rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(data.to_vec())
    })
}
