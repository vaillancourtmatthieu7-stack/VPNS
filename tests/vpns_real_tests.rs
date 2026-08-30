use vpns_real::transport::framing::{decode_header, encode_frame};
use vpns_real::transport::replay_protection::ReplayWindow;

#[test]
fn framing_roundtrip_header() {
    let frame = encode_frame(42, b"hello").unwrap();
    let (sequence, length) = decode_header(&frame).unwrap();

    assert_eq!(sequence, 42);
    assert_eq!(length, 5);
}

#[test]
fn replay_protection_rejects_duplicate() {
    let mut window = ReplayWindow::new();

    assert!(window.accept(1));
    assert!(!window.accept(1));
    assert!(window.accept(2));
}

use vpns_real::vortex::{ConstructorDirective, Vortex};

#[test]
fn constructor_directive_enters_vortex() {
    let directive = ConstructorDirective::new("construction VPNS", 7000.0);

    let mut vortex = Vortex::new();

    let state = vortex.process(directive).unwrap();

    assert_eq!(state.signal.frequency_hz, 7000.0);
    assert_eq!(state.signal.phase_rad, 0.0);
    assert_eq!(state.signal.amplitude, 1.0);
    assert!(state.validated);
    assert!(vortex.validate());
}

#[test]
fn frequency_phase_amplitude_pipeline() {
    let mut directive = ConstructorDirective::new("signal pipeline", 8000.0);

    directive.phase_rad = 1.0;
    directive.amplitude = 2.0;

    let mut vortex = Vortex::new();

    let state = vortex.process(directive).unwrap();

    assert_eq!(state.signal.frequency_hz, 8000.0);
    assert_eq!(state.signal.phase_rad, 1.0);
    assert_eq!(state.signal.amplitude, 2.0);
    assert!(state.temporal_feature.is_finite());
    assert!(state.spatial_feature.is_finite());
    assert!(vortex.validate());
}
