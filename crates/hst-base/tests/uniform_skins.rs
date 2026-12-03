//! B895: with no `uniform_skins` line in debug.txt, every Adreno takes uniform skins (players drew nowhere on an
//! Adreno 740 otherwise); other GPUs keep the layout they had.

use bevy::render::is_adreno_name;

#[test]
fn every_adreno_takes_uniform_skins_by_default() {
    for name in ["Adreno (TM) 740", "Adreno (TM) 732", "Adreno (TM) 730", "Adreno (TM) 642L"] {
        assert!(is_adreno_name(name), "{name}");
    }
}

#[test]
fn other_gpus_keep_their_skin_layout() {
    for name in [
        "NVIDIA GeForce RTX 4070",
        "AMD Radeon RX 7900 XTX (RADV NAVI31)",
        "Mali-G710",
        "PowerVR D-Series DXT-48-1536 MC1",
        "Qualcomm(R) Adreno(TM) X1-85 GPU",
        "",
    ] {
        assert!(!is_adreno_name(name), "{name}");
    }
}
