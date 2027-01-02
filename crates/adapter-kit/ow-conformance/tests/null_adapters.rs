#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The null adapters must pass the same suite as every real adapter.

use ow_conformance as conformance;
use ow_null::{
    InlineTasks, LoopbackNet, MemoryStorage, NullAnimation, NullAudio, NullCodec, NullDialogue,
    NullGeodata, NullModels, NullNav, NullPhysics, NullPlatform, NullRender, NullScript,
    NullTelemetry, NullUi, ScriptedDialogue,
};

#[test]
fn null_render_conforms() {
    conformance::check_render(&mut NullRender::new())
        .into_result()
        .unwrap();
}

#[test]
fn null_physics_conforms() {
    conformance::check_physics(&mut NullPhysics::new())
        .into_result()
        .unwrap();
}

#[test]
fn memory_storage_conforms_writable_and_read_only() {
    conformance::check_storage(&mut MemoryStorage::new())
        .into_result()
        .unwrap();
    conformance::check_storage(&mut MemoryStorage::new().read_only())
        .into_result()
        .unwrap();
}

#[test]
fn null_geodata_conforms() {
    conformance::check_geodata(&mut NullGeodata::new())
        .into_result()
        .unwrap();
}

#[test]
fn hub_net_conforms() {
    let hub = ow_null::NetHub::new(1);
    let mut server = hub.server();
    let mut client = hub.join();
    conformance::check_net_pair(&mut server, &mut client)
        .into_result()
        .unwrap();
}

#[test]
fn loopback_net_conforms() {
    let (mut server, mut client) = LoopbackNet::pair();
    conformance::check_net_pair(&mut server, &mut client)
        .into_result()
        .unwrap();
}

#[test]
fn null_codec_conforms() {
    conformance::check_codec(&NullCodec).into_result().unwrap();
}

#[test]
fn null_media_adapters_conform() {
    conformance::check_audio(&mut NullAudio::new())
        .into_result()
        .unwrap();
    conformance::check_animation(&mut NullAnimation::new())
        .into_result()
        .unwrap();
    conformance::check_models(&NullModels)
        .into_result()
        .unwrap();
    conformance::check_ui(&mut NullUi::new())
        .into_result()
        .unwrap();
}

#[test]
fn null_system_adapters_conform() {
    conformance::check_platform(&mut NullPlatform::new())
        .into_result()
        .unwrap();
    conformance::check_task(&mut InlineTasks::new())
        .into_result()
        .unwrap();
    conformance::check_nav(&mut NullNav::new())
        .into_result()
        .unwrap();
    conformance::check_telemetry(&mut NullTelemetry::new())
        .into_result()
        .unwrap();
    conformance::check_dialogue(&mut NullDialogue::new())
        .into_result()
        .unwrap();
    let words = "A very long book, and one about boats. Then I would have a boat.";
    conformance::check_dialogue(&mut ScriptedDialogue::new([words.to_owned()]))
        .into_result()
        .unwrap();
    conformance::check_script(&mut NullScript::new())
        .into_result()
        .unwrap();
}

#[test]
fn every_report_runs_at_least_one_check() {
    assert!(conformance::check_render(&mut NullRender::new()).check_count() >= 7);
    assert!(conformance::check_physics(&mut NullPhysics::new()).check_count() >= 6);
}

#[test]
fn null_voice() {
    conformance::check_narrator(&mut ow_null::NullNarrator)
        .into_result()
        .unwrap();
    conformance::check_narrator(&mut ow_null::WritingNarrator::new())
        .into_result()
        .unwrap();
    conformance::check_microphone(&mut ow_null::NullMicrophone::new())
        .into_result()
        .unwrap();
    conformance::check_microphone(&mut ow_null::FedMicrophone::new())
        .into_result()
        .unwrap();
    conformance::check_echo(|| Box::new(ow_null::NullEcho), false)
        .into_result()
        .unwrap();
    conformance::check_voice_codec(&ow_null::PlainVoiceCodec)
        .into_result()
        .unwrap();
}

#[test]
fn a_device_that_does_nothing() {
    conformance::check_device(&mut ow_null::NullDevice::new())
        .into_result()
        .unwrap();
}

#[test]
fn files_in_memory() {
    conformance::check_files(&mut ow_null::MemoryFiles::default())
        .into_result()
        .unwrap();
}
