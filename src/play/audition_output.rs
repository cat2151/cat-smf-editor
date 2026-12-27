use super::Command;
use crate::play::audition_native::Native;
use crate::play::instance_cache::Cache;
use crate::play::layer_render::Render;
use cat_smf_editor::message;
use cat_smf_editor::score::instrument::Patch;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

#[path = "audio_boundary.rs"]
mod boundary;

/// A track's plugin with its held-note state, carried into the next stream.
type Reusable = Cache<(Native, Render)>;

/// Keeps plugin ownership on the UI thread while opening one track per frame.
pub(super) struct Builder {
    parameter_context: Option<String>,
    device: cpal::Device,
    supported: cpal::SupportedStreamConfig,
    reusable: Reusable,
    master: Option<cat_smf_editor::chain::Chain>,
    natives: Vec<Native>,
    renders: Vec<Render>,
    patches: Vec<(usize, Patch)>,
    /// Settles of the plugins opened for this stream, by index into `renders`.
    settles: Vec<(usize, super::super::audition_native::settle::Settle)>,
}

impl Builder {
    pub fn new(previous: Option<Voice>) -> Result<Self, String> {
        let _span = cat_smf_editor::startup_trace::span("audio_device_config");
        let device = cpal::default_host()
            .default_output_device()
            .ok_or(message::no_audio_output_device())?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let (reusable, master) = match previous {
            Some(voice) if voice.rate == supported.sample_rate().0 => voice.into_reusable(),
            _ => (Reusable::default(), None),
        };
        Ok(Self {
            parameter_context: None,
            device,
            supported,
            reusable,
            master,
            natives: Vec::new(),
            renders: Vec::new(),
            patches: Vec::new(),
            settles: Vec::new(),
        })
    }

    pub fn track(&mut self, track: usize, patch: &Patch) -> Result<(), String> {
        let _span = cat_smf_editor::startup_trace::span("audio_track_plugins");
        let (native, render, opened) = take_or_open(
            &mut self.reusable,
            track,
            patch,
            self.supported.sample_rate().0,
        )
        .map_err(|e| message::track_error(track + 1, e))?;
        // SAFETY: the settle runs in `Voice::stream` before the stream starts.
        if let Some(settle) = opened.then(|| unsafe { native.settle() }).flatten() {
            self.settles.push((self.renders.len(), settle));
        }
        self.natives.push(native);
        self.renders.push(render);
        self.patches.push((track, patch.clone()));
        Ok(())
    }

    pub fn master(
        &mut self,
        settings: &cat_smf_editor::master_effects::Settings,
    ) -> Result<(), String> {
        if settings.effects.is_empty() {
            self.master = None;
        } else if self.master.is_none() {
            self.master = Some(
                cat_smf_editor::chain::Chain::open_master(self.supported.sample_rate().0, settings)
                    .map_err(message::master)?,
            );
        }
        Ok(())
    }

    pub fn pump(&self) {
        for native in &self.natives {
            native.pump();
        }
        if let Some(master) = &self.master {
            master.pump();
        }
    }

    pub fn automation(
        &mut self,
        plans: &super::super::automation::Automation,
    ) -> Result<(), String> {
        if let Some(error) = &plans.error {
            return Err(error.clone());
        }
        let mut names = Vec::new();
        for plan in plans.owners.iter() {
            let index = self
                .patches
                .iter()
                .position(|(track, _)| *track == plan.owner)
                .ok_or(cat_smf_editor::i18n::t("automation_owner_not_open"))?;
            let bindings = self.natives[index].prepare_automation(plan)?;
            self.renders[index].set_automation(bindings);
            names.extend(plan.curves.iter().map(|c| {
                format!(
                    "Track {} / layer {} / {} / {}",
                    plan.owner + 1,
                    c.target.layer,
                    c.path,
                    c.name
                )
            }));
        }
        self.parameter_context = (!names.is_empty()).then(|| names.join("; "));
        Ok(())
    }

    pub fn finish(self, auto_gain_disabled: bool) -> Result<Voice, String> {
        Voice::stream(self, auto_gain_disabled)
    }
}

pub(super) struct Voice {
    pub parameter_context: Option<String>,
    // Declaration order stops the callback before freeing plugins on the UI thread.
    stream: cpal::Stream,
    pub natives: Vec<Native>,
    cached: Reusable,
    pub master: Option<cat_smf_editor::chain::Chain>,
    pub patches: Vec<(usize, Patch)>,
    pub mailbox: Arc<Mutex<Command>>,
    pub rate: u32,
    pub failed: Arc<AtomicBool>,
    // The stopped callback's note state supplies note-offs before plugins are parked.
    renders: Arc<Mutex<Vec<Render>>>,
    diagnostics: Arc<crate::play::audio_diagnostics::Counters>,
    monitor: crate::play::audio_diagnostics::Monitor,
    resting: Arc<super::mix::Resting>,
}
impl Voice {
    /// Active and dormant plugins are reused per track, reloading state when needed.
    pub fn open(
        patches: &[(usize, Patch)],
        previous: Option<Self>,
        master_settings: &cat_smf_editor::master_effects::Settings,
        auto_gain_disabled: bool,
    ) -> Result<Self, String> {
        Self::open_automated(
            patches,
            previous,
            master_settings,
            auto_gain_disabled,
            &Default::default(),
        )
    }

    pub fn open_automated(
        patches: &[(usize, Patch)],
        previous: Option<Self>,
        master_settings: &cat_smf_editor::master_effects::Settings,
        auto_gain_disabled: bool,
        automation: &super::super::automation::Automation,
    ) -> Result<Self, String> {
        let mut builder = Builder::new(previous)?;
        for (track, patch) in patches {
            builder.track(*track, patch)?;
        }
        builder.master(master_settings)?;
        builder.automation(automation)?;
        builder.finish(auto_gain_disabled)
    }

    fn stream(builder: Builder, auto_gain_disabled: bool) -> Result<Self, String> {
        let _span = cat_smf_editor::startup_trace::span("audio_stream_start");
        let Builder {
            parameter_context,
            device,
            supported,
            reusable,
            master,
            natives,
            mut renders,
            patches,
            settles,
        } = builder;
        let config = supported.config();
        let rate = config.sample_rate.0;
        // The tracks opened since the previous play have had time to load meanwhile.
        for (index, settle) in settles {
            settle.run(&mut renders[index], rate, &AtomicBool::new(false));
        }
        let master_pointer = master.as_ref().map(|m| unsafe { m.audio_ref() });
        let renders = Arc::new(Mutex::new(renders));
        let mailbox = Arc::new(Mutex::new(Command {
            auto_gain_disabled,
            ..Command::default()
        }));
        let failed = Arc::new(AtomicBool::new(false));
        let diagnostics = Arc::new(crate::play::audio_diagnostics::Counters::new(natives.len()));
        let mut mixer = super::mix::Mixer::new(
            rate,
            usize::from(config.channels),
            renders.lock().unwrap().len(),
            master_pointer,
        );
        mixer.diagnostics = Some(diagnostics.clone());
        let resting = mixer.resting.clone();
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => build::<f32>(
                &device,
                &config,
                renders.clone(),
                mixer,
                mailbox.clone(),
                failed.clone(),
                diagnostics.clone(),
            ),
            cpal::SampleFormat::I16 => build::<i16>(
                &device,
                &config,
                renders.clone(),
                mixer,
                mailbox.clone(),
                failed.clone(),
                diagnostics.clone(),
            ),
            cpal::SampleFormat::U16 => build::<u16>(
                &device,
                &config,
                renders.clone(),
                mixer,
                mailbox.clone(),
                failed.clone(),
                diagnostics.clone(),
            ),
            format => return Err(message::unsupported_audio_format(format)),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            parameter_context,
            stream,
            natives,
            cached: reusable,
            master,
            patches,
            mailbox,
            rate,
            failed,
            renders,
            diagnostics,
            monitor: Default::default(),
            resting,
        })
    }

    /// Stops the stream and silences held notes before parking the active plugins.
    fn into_reusable(self) -> (Reusable, Option<cat_smf_editor::chain::Chain>) {
        drop(self.stream);
        let renders = Arc::try_unwrap(self.renders)
            .ok()
            .and_then(|m| m.into_inner().ok())
            .unwrap_or_default();
        if renders.len() != self.natives.len() {
            return (self.cached, self.master);
        }
        let mut reusable = self.cached;
        let active = self
            .patches
            .into_iter()
            .zip(self.natives)
            .zip(renders)
            .map(|(((track, patch), native), render)| (track, patch, native, render));
        for (track, patch, native, mut render) in active {
            let mut silent = [0.0; 2048];
            if !render.process(&[0; 128], &[0; 128], 1, &mut silent, 2) {
                continue;
            }
            // All Sound Off also stops release voices in plugins supporting CC120.
            if !native.silence(&mut silent) {
                continue;
            }
            if native.automated {
                if let Ok(native) = native.restore_baseline(self.rate) {
                    let render = unsafe { native.render() };
                    reusable.put(track, patch, (native, render));
                }
            } else {
                reusable.put(track, patch, (native, render));
            }
        }
        (reusable, self.master)
    }

    pub fn pump_cached(&self) {
        for (native, _) in self.cached.values() {
            native.pump();
        }
    }
    pub fn poll_diagnostics(&mut self) {
        let generation = self.mailbox.try_lock().ok().map(|c| c.generation);
        if let Some(generation) = generation {
            self.monitor.poll(
                &self.diagnostics,
                generation,
                self.failed.load(Ordering::Relaxed),
            );
        }
    }
    /// Whether the stream skips its plugins on the latest command; false while it is locked.
    pub fn resting(&self) -> bool {
        let generation = self.mailbox.try_lock().ok().map(|c| c.generation);
        generation.is_some_and(|generation| self.resting.on(generation))
    }
    pub fn clear_cached(&mut self) {
        self.cached = Reusable::default();
    }
    pub fn automated(&self) -> bool {
        self.natives.iter().any(|n| n.automated)
    }
    pub fn diagnostic_id(&self) -> u64 {
        self.diagnostics.id()
    }
    pub fn parameter_error(&self) -> Option<i32> {
        self.renders
            .lock()
            .ok()?
            .iter()
            .find_map(|r| r.parameter_error)
    }
    #[cfg(test)]
    pub fn cached_count(&self) -> usize {
        self.cached.values().count()
    }
}

#[path = "audition_refresh.rs"]
mod refresh;

#[path = "audition_drums.rs"]
mod drums;

#[cfg(test)]
#[path = "automation/refresh_tests.rs"]
mod refresh_tests;

/// Reuses an identical plugin (false), else reloads this track's plugins or opens anew (true).
fn take_or_open(
    reusable: &mut Reusable,
    track: usize,
    patch: &Patch,
    rate: u32,
) -> Result<(Native, Render, bool), String> {
    let reloaded = match reusable.take(track, patch) {
        Some(((native, render), false)) => return Ok((native, render, false)),
        Some(((native, _), true)) => native.reload(rate, patch).ok(),
        None => None,
    };
    let native = match reloaded {
        Some(native) => native,
        None => Native::open(rate, patch)?,
    };
    let render = unsafe { native.render() };
    Ok((native, render, true))
}

fn build<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    renders: Arc<Mutex<Vec<Render>>>,
    mut mixer: super::mix::Mixer,
    mailbox: Arc<Mutex<Command>>,
    failed: Arc<AtomicBool>,
    diagnostics: Arc<crate::play::audio_diagnostics::Counters>,
) -> Result<cpal::Stream, String> {
    let channels = usize::from(config.channels);
    let rate = config.sample_rate.0;
    let mut command = mailbox.lock().unwrap().clone();
    let tap = crate::play::analysis::Tap::register(rate);
    let callback_failed = failed.clone();
    let device_diagnostics = diagnostics.clone();
    let mut dropouts = crate::play::audio_diagnostics::Dropouts::new(rate);
    // cpal's own raise of its callback thread does not take effect, so the first callback does it.
    let mut boosted = false;
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                let entered = std::time::Instant::now();
                if !boosted {
                    mixer.boost();
                    boosted = true;
                }
                dropouts.begin(data.len() / channels, entered, &diagnostics);
                // The UI also excludes rendering while delivering native metadata
                // notifications and refreshing their instance-local bindings.
                let Some(mut pointers) =
                    boundary::render_lock(&renders, data.len() / channels, rate)
                else {
                    diagnostics.lock_miss();
                    data.fill(T::EQUILIBRIUM);
                    dropouts.end(entered);
                    return;
                };
                if let Ok(latest) = mailbox.try_lock() {
                    command = latest.clone();
                }
                let mut offset = 0;
                while offset < data.len() {
                    let max = (data.len() - offset) / channels;
                    // SAFETY: Voice stops this one stream before destroying every Native.
                    let mixed = mixer.block(&mut pointers, &command, max, &callback_failed);
                    diagnostics.block(command.generation, mixed);
                    if callback_failed.load(Ordering::Relaxed) {
                        diagnostics.failure(1);
                    }
                    if (!cat_smf_editor::startup_trace::audio_started()
                        || cat_smf_editor::startup_trace::audio_pending())
                        && command.parts.iter().any(|part| part.sequence.is_some())
                    {
                        cat_smf_editor::startup_trace::audio_block(mixed);
                    }
                    tap.write(mixed, channels);
                    for (target, sample) in data[offset..].iter_mut().zip(mixed) {
                        *target = T::from_sample(sample.clamp(-1.0, 1.0));
                    }
                    offset += mixed.len();
                    command.progress.store(mixer.elapsed, Ordering::Relaxed);
                }
                dropouts.end(entered);
            },
            move |_| {
                device_diagnostics.failure(2);
                failed.store(true, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| e.to_string())
}
