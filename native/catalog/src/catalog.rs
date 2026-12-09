// The player validates these sources against its current SDK in the bundled-registry tests.
pub const MANIFESTS: [(&str, &str); 5] = [
    (
        "network-stream.opplugin.json",
        include_str!("network-stream.opplugin.json"),
    ),
    (
        "capture-tools.opplugin.json",
        include_str!("capture-tools.opplugin.json"),
    ),
    (
        "subtitle-typography.opplugin.json",
        include_str!("subtitle-typography.opplugin.json"),
    ),
    ("xefg.opplugin.json", include_str!("xefg.opplugin.json")),
    ("dlssnr.opplugin.json", include_str!("dlssnr.opplugin.json")),
];
