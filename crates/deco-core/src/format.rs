//! Labels derived from the speed test. The limits are those of the vendor app
//! (`archive/app/MECHANICS.md`). Rates are formatted in `src/lib/format.ts`.

/// Range that a download result falls in.
pub fn speed_band(down_kbps: f64) -> &'static str {
    let mbps = down_kbps / 1000.0;
    if mbps >= 50.0 {
        "≥ 50 Mbps"
    } else if mbps >= 15.0 {
        "15 – 50 Mbps"
    } else if mbps >= 8.0 {
        "8 – 15 Mbps"
    } else if mbps > 0.0 {
        "below 8 Mbps"
    } else {
        "no result"
    }
}

/// Score of a download result, from 0 to 60.
pub fn speed_score(down_kbps: f64) -> u32 {
    let mbps = down_kbps / 1000.0;
    if mbps >= 100.0 {
        60
    } else if mbps >= 50.0 {
        50
    } else if mbps >= 30.0 {
        40
    } else if mbps >= 15.0 {
        30
    } else if mbps >= 8.0 {
        20
    } else if mbps > 0.0 {
        10
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_changes_at_each_limit() {
        for (kbps, band) in [
            (0.0, "no result"),
            (5_000.0, "below 8 Mbps"),
            (8_000.0, "8 – 15 Mbps"),
            (15_000.0, "15 – 50 Mbps"),
            (50_000.0, "≥ 50 Mbps"),
        ] {
            assert_eq!(speed_band(kbps), band);
        }
    }

    #[test]
    fn score_changes_at_each_limit() {
        for (kbps, score) in [
            (0.0, 0),
            (500.0, 10),
            (8_000.0, 20),
            (15_000.0, 30),
            (30_000.0, 40),
            (50_000.0, 50),
            (100_000.0, 60),
        ] {
            assert_eq!(speed_score(kbps), score);
        }
    }
}
