//! VOICEVOX engine の REST API。
use super::{QUERY_SPEAKER, Voice};
use std::time::Duration;

pub struct Client {
    url: String,
    agent: ureq::Agent,
}

impl Client {
    pub fn new(url: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(2)))
            .build()
            .new_agent();
        Self {
            url: url.trim_end_matches('/').to_owned(),
            agent,
        }
    }

    /// engine が応答すればその version。
    pub fn version(&self) -> Result<String, String> {
        let response = self
            .agent
            .get(format!("{}/version", self.url))
            .config()
            .timeout_global(Some(Duration::from_secs(2)))
            .build()
            .call()
            .map_err(|e| format!("VOICEVOX /version: {e}"))?;
        let version = body("/version", response)?;
        Ok(version.trim().trim_matches('"').to_owned())
    }

    /// 譜面 JSON を ずんだもん ハミングで歌わせ、`rate` Hz・stereo・16bit の WAV を返す。
    pub fn sing(&self, score_json: &str, rate: u32) -> Result<Vec<u8>, String> {
        self.sing_as(score_json, rate, &Voice::default())
    }

    pub fn voices(&self) -> Result<Vec<Voice>, String> {
        let response = self
            .agent
            .get(format!("{}/singers", self.url))
            .config()
            .timeout_global(Some(Duration::from_secs(5)))
            .build()
            .call()
            .map_err(|e| format!("VOICEVOX /singers: {e}"))?;
        voicevox_voices::voices(&body("/singers", response)?)
    }

    pub fn sing_as(&self, score_json: &str, rate: u32, voice: &Voice) -> Result<Vec<u8>, String> {
        if !self.voices()?.iter().any(|v| v.same_style(voice)) {
            return Err(crate::i18n::render(
                "voicevox_voice_unavailable",
                &[("voice", &voice.label().to_string())],
            ));
        }
        let query = self.post(
            &format!("/sing_frame_audio_query?speaker={QUERY_SPEAKER}"),
            score_json.as_bytes(),
        )?;
        let mut query: serde_json::Value = serde_json::from_slice(&query)
            .map_err(|e| format!("VOICEVOX /sing_frame_audio_query: {e}"))?;
        let fields = query
            .as_object_mut()
            .ok_or(crate::i18n::t("voicevox_query_not_object"))?;
        fields.insert("outputSamplingRate".into(), rate.into());
        fields.insert("outputStereo".into(), true.into());
        self.post(
            &format!("/frame_synthesis?speaker={}", voice.style_id),
            query.to_string().as_bytes(),
        )
    }

    fn post(&self, path: &str, json: &[u8]) -> Result<Vec<u8>, String> {
        let response = self
            .agent
            .post(format!("{}{path}", self.url))
            .header("Content-Type", "application/json")
            .send(json)
            .map_err(|e| format!("VOICEVOX {path}: {e}"))?;
        let status = response.status();
        let mut response = response;
        // ureq の既定上限 10 MiB は 48kHz stereo 16bit で約55秒分にしかならない。
        let bytes = response
            .body_mut()
            .with_config()
            .limit(u64::MAX)
            .read_to_vec()
            .map_err(|e| format!("VOICEVOX {path}: {e}"))?;
        if !status.is_success() {
            return Err(format!(
                "VOICEVOX {path}: {status} {}",
                String::from_utf8_lossy(&bytes)
            ));
        }
        Ok(bytes)
    }
}

fn body(path: &str, mut response: ureq::http::Response<ureq::Body>) -> Result<String, String> {
    let status = response.status();
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("VOICEVOX {path}: {e}"))?;
    if status.is_success() {
        Ok(text)
    } else {
        Err(format!("VOICEVOX {path}: {status} {text}"))
    }
}
