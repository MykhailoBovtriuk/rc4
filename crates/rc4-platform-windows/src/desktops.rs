use rc4_proto::DesktopState;

const GUID_BYTES: usize = 16;

/// Reads Explorer's `VirtualDesktopIDs` (the GUIDs of all desktops, in order)
/// and `CurrentVirtualDesktop` (one GUID) registry values.
pub fn desktop_state(ids: &[u8], current: Option<&[u8]>) -> DesktopState {
    if ids.is_empty() || !ids.len().is_multiple_of(GUID_BYTES) {
        return DesktopState {
            current: None,
            total: None,
        };
    }
    let total = u8::try_from(ids.len() / GUID_BYTES).ok();
    let current = current.and_then(|cur| {
        ids.as_chunks::<GUID_BYTES>()
            .0
            .iter()
            .position(|id| id.as_slice() == cur)
            .and_then(|i| u8::try_from(i + 1).ok())
    });
    DesktopState { current, total }
}

/// Presses of next (positive) or previous (negative) that reach desktop `target`.
pub fn steps_to(state: &DesktopState, target: u8) -> Option<i16> {
    let (current, total) = (state.current?, state.total?);
    (1..=total)
        .contains(&target)
        .then(|| i16::from(target) - i16::from(current))
}
