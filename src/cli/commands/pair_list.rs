use crate::gateway::PairedDevice;

/// Characters of a push token that are shown: enough to tell two devices apart.
const TOKEN_PREVIEW_CHARS: usize = 16;

/// The text of `jcode pair --list`.
///
/// A device sends its own name, id and push token when it pairs, so none of them
/// can be trusted to be ASCII or free of terminal escape sequences.
pub(super) fn format_paired_devices(devices: &[PairedDevice]) -> String {
    if devices.is_empty() {
        return "No paired devices.\n".to_string();
    }
    let mut out = String::from("\x1b[1mPaired devices:\x1b[0m\n\n");
    for device in devices {
        out.push_str(&format!(
            "  \x1b[36m{}\x1b[0m  ({})\n    Paired: {}  Last seen: {}\n",
            printable(&device.name),
            printable(&device.id),
            device.paired_at,
            device.last_seen
        ));
        if let Some(token) = &device.apns_token {
            let preview: String = token.chars().take(TOKEN_PREVIEW_CHARS).collect();
            out.push_str(&format!("    APNs: {}...\n", printable(&preview)));
        }
        out.push('\n');
    }
    out
}

/// `text` with control characters escaped, so that a device cannot restyle or
/// overwrite the list.
fn printable(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let escaped = c.is_control().then(|| c.escape_default());
            let plain = escaped.is_none().then_some(c);
            escaped.into_iter().flatten().chain(plain)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, apns_token: Option<&str>) -> PairedDevice {
        PairedDevice {
            id: format!("id-{}", name.len()),
            name: name.to_string(),
            token_hash: String::new(),
            apns_token: apns_token.map(str::to_string),
            paired_at: "2026-12-01".to_string(),
            last_seen: "2026-12-02".to_string(),
        }
    }

    #[test]
    fn lists_every_device_when_a_push_token_is_not_ascii() {
        let text = format_paired_devices(&[
            device("phone", Some("aaaaaaaaaaaaaaaäbc")),
            device("tablet", Some("0123456789abcdef0123")),
            device("watch", Some("short")),
            device("web", None),
        ]);
        assert!(text.contains("APNs: aaaaaaaaaaaaaaaä...\n"), "{text}");
        assert!(text.contains("APNs: 0123456789abcdef...\n"), "{text}");
        assert!(text.contains("APNs: short...\n"), "{text}");
        assert!(text.contains("web\x1b[0m  (id-3)\n"), "{text}");
        assert_eq!(text.matches("APNs:").count(), 3);
    }

    #[test]
    fn escapes_control_characters_sent_by_a_device() {
        let text = format_paired_devices(&[device("Zoë\x1b[2J\n", Some("\x07token"))]);
        assert!(text.contains("Zoë\\u{1b}[2J\\n\x1b[0m"), "{text}");
        assert!(text.contains("APNs: \\u{7}token..."), "{text}");
    }

    #[test]
    fn says_when_nothing_is_paired() {
        assert_eq!(format_paired_devices(&[]), "No paired devices.\n");
    }
}
