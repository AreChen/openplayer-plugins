use openplayer_plugin_sdk::{PlaybackContext, export_plugin};

// Command indices follow the three sizes in this plugin's manifest.
const SCALES: [f64; 3] = [0.8, 1.0, 1.25];
const OPEN_TYPOGRAPHY: u32 = 3;

fn select_size(action: u32, current: f64) -> Option<u32> {
    let current = if current.is_finite() && current > 0.0 {
        current
    } else {
        1.0
    };
    // mpv can report rounded float values for properties originally set as doubles.
    let tolerance = 0.0001;
    let index = match action {
        0 => SCALES
            .iter()
            .rposition(|&scale| scale < current - tolerance)
            .unwrap_or(0),
        1 => 1,
        2 => SCALES
            .iter()
            .position(|&scale| scale > current + tolerance)
            .unwrap_or(2),
        _ => return None,
    };
    Some(index as u32)
}

fn invoke(action: u32, state: PlaybackContext) -> Option<u32> {
    match action {
        OPEN_TYPOGRAPHY => Some(OPEN_TYPOGRAPHY),
        _ => select_size(action, state.subtitle_scale),
    }
}

export_plugin!(invoke);

#[cfg(test)]
mod tests {
    use super::{openplayer_invoke_v2, select_size};

    #[test]
    fn adjacent_size_depends_on_the_current_mpv_property() {
        assert_eq!(select_size(2, 0.8), Some(1));
        assert_eq!(select_size(2, 1.0), Some(2));
        assert_eq!(select_size(0, 1.25), Some(1));
        assert_eq!(select_size(0, 1.0), Some(0));
        assert_eq!(select_size(0, 1.11), Some(1));
        assert_eq!(select_size(2, 1.11), Some(2));
        assert_eq!(select_size(2, f64::from(0.8_f32)), Some(1));
    }

    #[test]
    fn limits_reset_and_invalid_inputs() {
        assert_eq!(select_size(0, 0.8), Some(0));
        assert_eq!(select_size(2, 1.25), Some(2));
        assert_eq!(select_size(1, 0.5), Some(1));
        assert_eq!(select_size(0, f64::NAN), Some(0));
        assert_eq!(select_size(3, 1.0), None);
    }

    #[test]
    fn exported_entry_point_reads_the_hosts_subtitle_scale() {
        assert_eq!(openplayer_invoke_v2(2, 1, 5_000, 10_000, 0.8), 1);
        assert_eq!(openplayer_invoke_v2(2, 1, 5_000, 10_000, 1.0), 2);
        assert_eq!(openplayer_invoke_v2(3, 0, 0, 0, 1.0), 3);
        assert_eq!(openplayer_invoke_v2(99, 0, 0, 0, 1.0), -1);
    }
}
