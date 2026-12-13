use std::process::Command;

pub fn resolve(input: &str) -> Result<tempfile::TempDir, String> {
    let url = url::Url::parse(input.trim()).map_err(|_| "Ingresá una URL completa.")?;
    if url.scheme() != "https"
        || !matches!(
            url.host_str(),
            Some("youtube.com" | "www.youtube.com" | "m.youtube.com" | "youtu.be")
        )
    {
        return Err("Ingresá un enlace HTTPS de YouTube.".into());
    }
    let media = tempfile::tempdir().map_err(|e| e.to_string())?;
    let output = Command::new("yt-dlp")
        .current_dir(media.path())
        .args([
            "--ignore-config",
            "--no-playlist",
            "--socket-timeout",
            "10",
            "--retries",
            "1",
            "-f",
            "bv[height<=720]+ba/b[height<=720]/b",
            "--merge-output-format",
            "mkv",
            "--remux-video",
            "mkv",
            "--no-progress",
            "--write-info-json",
            "-o",
            "video.%(ext)s",
            "--",
            url.as_str(),
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr)
            .lines()
            .last()
            .unwrap_or("Falló yt-dlp")
            .to_owned());
    }
    let info = std::fs::read(media.path().join("video.info.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    if let Some(info) = info {
        let language = info["language"].as_str().unwrap_or("en");
        let manual = info["subtitles"].as_object();
        let automatic = info["automatic_captions"].as_object();
        let track = manual
            .and_then(|tracks| {
                tracks
                    .keys()
                    .filter(|key| key.as_str() != "live_chat")
                    .min_by_key(|key| {
                        let base = key.split('-').next().unwrap_or("");
                        if key.as_str() == language {
                            0
                        } else if base == language {
                            1
                        } else if base == "zh" {
                            2
                        } else if base == "en" {
                            3
                        } else {
                            4
                        }
                    })
            })
            .or_else(|| {
                automatic.and_then(|tracks| {
                    tracks
                        .keys()
                        .find(|key| key.ends_with("-orig"))
                        .or_else(|| tracks.get_key_value(language).map(|(key, _)| key))
                })
            });
        if let Some(track) = track {
            let result = Command::new("yt-dlp")
                .current_dir(media.path())
                .args([
                    "--ignore-config",
                    "--no-playlist",
                    "--skip-download",
                    "--write-subs",
                    "--write-auto-subs",
                    "--sub-format",
                    "json3",
                    "--sub-langs",
                    track,
                    "--socket-timeout",
                    "8",
                    "--retries",
                    "1",
                    "-o",
                    "video.%(ext)s",
                    "--load-info-json",
                    "video.info.json",
                ])
                .output();
            if !result.is_ok_and(|r| r.status.success()) {
                let _ = std::fs::write(media.path().join("caption-error"), "1");
            }
        }
    }
    Ok(media)
}
