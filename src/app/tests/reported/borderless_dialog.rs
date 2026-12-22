//! #1010: the viewer and its small auxiliary dialog travel together.
use super::super::*;

#[test]
fn routed_dialogs_park_and_restore_together_without_tiles() {
    let bundle = "com.citrix.receiver.icaviewer.mac";
    let config = Config::parse(&format!("version = 1\n[[rules]]\nbundle_id = '{bundle}'\naction = 'route'\nworkspace = 'B'\nwindows = 'all'")).unwrap();
    let target = WorkspaceId::parse("B").unwrap();
    let frames = [
        (window(10), rect(20, 100, 800, 640)),
        (window(11), rect(34, 20, 614, 64)),
    ];
    let mut snapshot = observation_for_windows(bundle, &frames[0].0, &frames);
    let crate::AppObservation::Complete { windows, .. } = &mut snapshot.applications[0] else {
        unreachable!()
    };
    for dialog in windows {
        dialog.resizable = false;
    }
    let mut runtime = runtime_with_config(
        FakeBackend {
            observation: Some(snapshot),
            frames: frames.clone().into(),
            ..FakeBackend::default()
        },
        config,
    );
    let cancel = AtomicBool::new(false);
    runtime.cycle(outputs(), &cancel).unwrap();
    for (id, _) in &frames {
        assert_eq!(runtime.workspaces.floating_workspace_of(id), Some(target));
        assert!(runtime.parked.contains_key(id));
    }
    runtime.switch(target, outputs(), &cancel).unwrap();
    for (id, _) in &frames {
        assert!(!runtime.parked.contains_key(id));
    }
}
