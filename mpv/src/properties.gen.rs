plain_property!(Include: CString = c"include"; impl SetProperty);

plain_property!(Profile: Vec<CString> = c"profile"; impl SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerOperationMode {
    #[serde(rename = "cplayer")]
    Cplayer,
    #[serde(rename = "pseudo-gui")]
    PseudoGui,
}
plain_property!(PlayerOperationMode: Self = c"player-operation-mode"; impl GetProperty);

plain_property!(Shuffle: bool = c"shuffle"; impl GetProperty + SetProperty);

plain_property!(Quiet: bool = c"quiet"; impl GetProperty + SetProperty);

plain_property!(ReallyQuiet: bool = c"really-quiet"; impl GetProperty + SetProperty);

plain_property!(Terminal: bool = c"terminal"; impl GetProperty + SetProperty);

// FIXME
// type: Output verbosity levels
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(MsgLevel: () = c"msg-level"; impl GetProperty + SetProperty);

plain_property!(DumpStats: CString = c"dump-stats"; impl GetProperty + SetProperty);

plain_property!(MsgColor: bool = c"msg-color"; impl GetProperty + SetProperty);

plain_property!(LogFile: CString = c"log-file"; impl GetProperty + SetProperty);

plain_property!(MsgModule: bool = c"msg-module"; impl GetProperty + SetProperty);

plain_property!(MsgTime: bool = c"msg-time"; impl GetProperty + SetProperty);

plain_property!(MediaControls: bool = c"media-controls"; impl GetProperty + SetProperty);

plain_property!(Config: bool = c"config"; impl GetProperty + SetProperty);

plain_property!(ConfigDir: CString = c"config-dir"; impl GetProperty + SetProperty);

plain_property!(ResetOnNextFile: Vec<CString> = c"reset-on-next-file"; impl GetProperty + SetProperty);

plain_property!(Scripts: Vec<CString> = c"scripts"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(ScriptOpts: () = c"script-opts"; impl GetProperty + SetProperty);

plain_property!(LoadScripts: bool = c"load-scripts"; impl GetProperty + SetProperty);

plain_property!(JsMemoryReport: bool = c"js-memory-report"; impl GetProperty + SetProperty);

plain_property!(Osc: bool = c"osc"; impl GetProperty + SetProperty);

plain_property!(Ytdl: bool = c"ytdl"; impl GetProperty + SetProperty);

plain_property!(YtdlFormat: CString = c"ytdl-format"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(YtdlRawOptions: () = c"ytdl-raw-options"; impl GetProperty + SetProperty);

plain_property!(LoadStatsOverlay: bool = c"load-stats-overlay"; impl GetProperty + SetProperty);

plain_property!(LoadConsole: bool = c"load-console"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoadAutoProfiles {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(LoadAutoProfiles: Self = c"load-auto-profiles"; impl GetProperty + SetProperty);

plain_property!(LoadSelect: bool = c"load-select"; impl GetProperty + SetProperty);

plain_property!(LoadPositioning: bool = c"load-positioning"; impl GetProperty + SetProperty);

plain_property!(LoadCommands: bool = c"load-commands"; impl GetProperty + SetProperty);

plain_property!(LoadContextMenu: bool = c"load-context-menu"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edition {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Index(i64),
}
plain_property!(Edition: Self = c"edition"; impl GetProperty + SetProperty);

plain_property!(FlattenEditions: bool = c"flatten-editions"; impl GetProperty + SetProperty);

plain_property!(DiscMenu: bool = c"disc-menu"; impl GetProperty + SetProperty);

plain_property!(ShowDependentTracks: bool = c"show-dependent-tracks"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Frames {
    #[serde(rename = "all")]
    All,
    #[serde(untagged)]
    Frames(i64),
}
plain_property!(Frames: Self = c"frames"; impl GetProperty + SetProperty);

// FIXME
// type: Relative time or percent position
// default_value: Some(String("none"))
// choices: None
// min: None, max: None
// plain_property!(Start: () = c"start"; impl GetProperty + SetProperty);

// FIXME
// type: Relative time or percent position
// default_value: Some(String("none"))
// choices: None
// min: None, max: None
// plain_property!(End: () = c"end"; impl GetProperty + SetProperty);

// FIXME
// type: Relative time or percent position
// default_value: Some(String("none"))
// choices: None
// min: None, max: None
// plain_property!(Length: () = c"length"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayDirection {
    #[serde(rename = "forward")]
    Forward,
    #[serde(rename = "backward")]
    Backward,
}
plain_property!(PlayDirection: Self = c"play-direction"; impl GetProperty + SetProperty);

plain_property!(RebaseStartTime: bool = c"rebase-start-time"; impl GetProperty + SetProperty);

// FIXME
// type: Time
// default_value: Some(String("no"))
// choices: None
// min: None, max: None
// plain_property!(AbLoopA: () = c"ab-loop-a"; impl GetProperty + SetProperty);

// FIXME
// type: Time
// default_value: Some(String("no"))
// choices: None
// min: None, max: None
// plain_property!(AbLoopB: () = c"ab-loop-b"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbLoopCount {
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Times(i64),
}
plain_property!(AbLoopCount: Self = c"ab-loop-count"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaylistStart {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Index(i64),
}
plain_property!(PlaylistStart: Self = c"playlist-start"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaylistInheritOptions {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "current")]
    Current,
}
plain_property!(PlaylistInheritOptions: Self = c"playlist-inherit-options"; impl GetProperty + SetProperty);

plain_property!(Pause: bool = c"pause"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeepOpen {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "always")]
    Always,
}
plain_property!(KeepOpen: Self = c"keep-open"; impl GetProperty + SetProperty);

plain_property!(KeepOpenPause: bool = c"keep-open-pause"; impl GetProperty + SetProperty);

plain_property!(ImageDisplayDuration: f64 = c"image-display-duration"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}
plain_property!(Aid: Self = c"aid"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}
plain_property!(Vid: Self = c"vid"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}
plain_property!(Sid: Self = c"sid"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondarySid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}
plain_property!(SecondarySid: Self = c"secondary-sid"; impl GetProperty + SetProperty);

plain_property!(Alang: Vec<CString> = c"alang"; impl GetProperty + SetProperty);

plain_property!(Slang: Vec<CString> = c"slang"; impl GetProperty + SetProperty);

plain_property!(Vlang: Vec<CString> = c"vlang"; impl GetProperty + SetProperty);

plain_property!(TrackAutoSelection: bool = c"track-auto-selection"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsWithMatchingAudio {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "forced")]
    Forced,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(SubsWithMatchingAudio: Self = c"subs-with-matching-audio"; impl GetProperty + SetProperty);

plain_property!(SubsMatchOsLanguage: bool = c"subs-match-os-language"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsFallback {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(SubsFallback: Self = c"subs-fallback"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsFallbackForced {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "always")]
    Always,
}
plain_property!(SubsFallbackForced: Self = c"subs-fallback-forced"; impl GetProperty + SetProperty);

plain_property!(LavfiComplex: CString = c"lavfi-complex"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioDisplay {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "embedded-first")]
    EmbeddedFirst,
    #[serde(rename = "external-first")]
    ExternalFirst,
}
plain_property!(AudioDisplay: Self = c"audio-display"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HlsBitrate {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "min")]
    Min,
    #[serde(rename = "max")]
    Max,
    #[serde(untagged)]
    Bitrate(i64),
}
plain_property!(HlsBitrate: Self = c"hls-bitrate"; impl GetProperty + SetProperty);

plain_property!(DisplayTags: Vec<CString> = c"display-tags"; impl GetProperty + SetProperty);

plain_property!(Demuxer: CString = c"demuxer"; impl GetProperty + SetProperty);

plain_property!(AudioDemuxer: CString = c"audio-demuxer"; impl GetProperty + SetProperty);

plain_property!(SubDemuxer: CString = c"sub-demuxer"; impl GetProperty + SetProperty);

plain_property!(DemuxerThread: bool = c"demuxer-thread"; impl GetProperty + SetProperty);

plain_property!(DemuxerTerminationTimeout: f64 = c"demuxer-termination-timeout"; impl GetProperty + SetProperty);

plain_property!(DemuxerCacheWait: bool = c"demuxer-cache-wait"; impl GetProperty + SetProperty);

plain_property!(PrefetchPlaylist: bool = c"prefetch-playlist"; impl GetProperty + SetProperty);

plain_property!(CachePause: bool = c"cache-pause"; impl GetProperty + SetProperty);

plain_property!(CachePauseInitial: bool = c"cache-pause-initial"; impl GetProperty + SetProperty);

plain_property!(CachePauseWait: f32 = c"cache-pause-wait"; impl GetProperty + SetProperty);

plain_property!(Mc: f32 = c"mc"; impl GetProperty + SetProperty);

plain_property!(AudioSamplerate: i64 = c"audio-samplerate"; impl GetProperty + SetProperty);

// FIXME
// type: Audio channels or channel map
// default_value: Some(String("auto-safe"))
// choices: None
// min: None, max: None
// plain_property!(AudioChannels: () = c"audio-channels"; impl GetProperty + SetProperty);

// FIXME
// type: Audio format
// default_value: Some(String("no"))
// choices: None
// min: None, max: None
// plain_property!(AudioFormat: () = c"audio-format"; impl GetProperty + SetProperty);

plain_property!(Speed: f64 = c"speed"; impl GetProperty + SetProperty);

plain_property!(Pitch: f64 = c"pitch"; impl GetProperty + SetProperty);

plain_property!(AudioPitchCorrection: bool = c"audio-pitch-correction"; impl GetProperty + SetProperty);

plain_property!(AudioDelay: f64 = c"audio-delay"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([]))
// choices: Some(["lavfi", "lavfi-bridge", "scaletempo", "scaletempo2", "lavfi-tempo", "format", "rubberband", "lavcac3enc", "drop", "abench", "acompressor", "acontrast", "acopy", "acue", "acrossfade", "acrossover", "acrusher", "adeclick", "adeclip", "adecorrelate", "adelay", "adenorm", "aderivative", "adrc", "adynamicequalizer", "adynamicsmooth", "aecho", "aemphasis", "aeval", "aexciter", "afade", "afftdn", "afftfilt", "afir", "aformat", "afreqshift", "afwtdn", "agate", "aiir", "aintegral", "ainterleave", "alatency", "alimiter", "allpass", "aloop", "amerge", "ametadata", "amix", "anequalizer", "anlmdn", "anull", "apad", "aperms", "aphaser", "aphaseshift", "apsyclip", "apulsator", "arealtime", "aresample", "areverse", "arnndn", "asegment", "aselect", "asendcmd", "asetnsamples", "asetpts", "asetrate", "asettb", "ashowinfo", "asidedata", "asoftclip", "aspectralstats", "asplit", "astats", "astreamselect", "asubboost", "asubcut", "asupercut", "asuperpass", "asuperstop", "atempo", "atilt", "atrim", "bandpass", "bandreject", "bass", "biquad", "channelmap", "channelsplit", "chorus", "compand", "compensationdelay", "crossfeed", "crystalizer", "dcshift", "deesser", "dialoguenhance", "drmeter", "dynaudnorm", "earwax", "ebur128", "equalizer", "extrastereo", "firequalizer", "flanger", "haas", "hdcd", "headphone", "highpass", "highshelf", "join", "loudnorm", "lowpass", "lowshelf", "mcompand", "pan", "replaygain", "rubberband", "silencedetect", "silenceremove", "speechnorm", "stereotools", "stereowiden", "superequalizer", "surround", "tiltshelf", "treble", "tremolo", "vibrato", "virtualbass", "volume", "volumedetect", "streamselect", "aphasemeter", "concat"])
// min: None, max: None
// plain_property!(Af: () = c"af"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([]))
// choices: Some(["format", "lavfi", "lavfi-bridge", "sub", "fingerprint", "vdpaupp", "vavpp", "gpu", "astreamselect", "addroi", "alphaextract", "amplify", "ass", "atadenoise", "avgblur", "avgblur_opencl", "backgroundkey", "bbox", "bench", "bilateral", "bilateral_cuda", "bitplanenoise", "blackdetect", "blackframe", "blockdetect", "blurdetect", "bm3d", "boxblur", "boxblur_opencl", "bwdif", "bwdif_cuda", "cas", "ccrepack", "chromahold", "chromakey", "chromakey_cuda", "chromanr", "chromashift", "ciescope", "codecview", "colorbalance", "colorchannelmixer", "colorcontrast", "colorcorrect", "colordetect", "colorize", "colorkey", "colorkey_opencl", "colorhold", "colorlevels", "colormatrix", "colorspace", "colorspace_cuda", "colortemperature", "convolution", "convolution_opencl", "copy", "cover_rect", "crop", "cropdetect", "cue", "curves", "datascope", "dblur", "dctdnoiz", "deband", "deblock", "decimate", "dedot", "deflate", "deflicker", "deinterlace_vaapi", "dejudder", "delogo", "denoise_vaapi", "deshake", "deshake_opencl", "despill", "detelecine", "dilation", "dilation_opencl", "doubleweave", "drawbox", "drawgraph", "drawgrid", "drawtext", "edgedetect", "elbg", "entropy", "epx", "eq", "erosion", "erosion_opencl", "estdif", "exposure", "extractplanes", "fade", "fftdnoiz", "fftfilt", "field", "fieldhint", "fieldmatch", "fieldorder", "fillborders", "find_rect", "floodfill", "format", "fps", "framerate", "framestep", "freezedetect", "fspp", "fsync", "gblur", "geq", "gradfun", "graphmonitor", "grayworld", "greyedge", "guided", "hflip", "histeq", "histogram", "hqdn3d", "hqx", "hstack", "hsvhold", "hsvkey", "hue", "huesaturation", "hwdownload", "hwmap", "hwupload", "hwupload_cuda", "idet", "il", "inflate", "interlace", "interleave", "kerndeint", "kirsch", "lagfun", "latency", "lenscorrection", "limitdiff", "limiter", "loop", "lumakey", "lut", "lut1d", "lut3d", "lutrgb", "lutyuv", "maskfun", "mcdeint", "median", "mergeplanes", "mestimate", "metadata", "minterpolate", "mix", "monochrome", "mpdecimate", "negate", "nlmeans", "nlmeans_opencl", "nnedi", "noformat", "noise", "normalize", "null", "oscilloscope", "owdenoise", "pad", "pad_cuda", "pad_opencl", "palettegen", "perms", "perspective", "phase", "photosensitivity", "pixdesctest", "pixelize", "pixscope", "pp7", "premultiply", "premultiply_dynamic", "prewitt", "prewitt_opencl", "procamp_vaapi", "program_opencl", "pseudocolor", "pullup", "qp", "random", "readeia608", "readvitc", "realtime", "removegrain", "removelogo", "repeatfields", "reverse", "rgbashift", "roberts", "roberts_opencl", "rotate", "sab", "scale", "vpp_amf", "sr_amf", "scale_cuda", "scale_vaapi", "scdet", "scharr", "scroll", "segment", "select", "selectivecolor", "sendcmd", "separatefields", "setdar", "setfield", "setparams", "setpts", "setrange", "setsar", "settb", "sharpness_vaapi", "shear", "showinfo", "showpalette", "shuffleframes", "shufflepixels", "shuffleplanes", "sidedata", "signalstats", "signature", "siti", "smartblur", "sobel", "sobel_opencl", "split", "spp", "stereo3d", "streamselect", "subtitles", "super2xsai", "swaprect", "swapuv", "tblend", "telecine", "thistogram", "thumbnail", "thumbnail_cuda", "tile", "tiltandshift", "tinterlace", "tlut2", "tmedian", "tmidequalizer", "tmix", "tonemap", "tonemap_opencl", "tonemap_vaapi", "tpad", "transpose", "transpose_cuda", "transpose_opencl", "transpose_vaapi", "trim", "unpremultiply", "unsharp", "unsharp_opencl", "untile", "uspp", "v360", "vaguedenoiser", "vectorscope", "vflip", "vfrdet", "vibrance", "vidstabdetect", "vidstabtransform", "vignette", "vmafmotion", "vstack", "w3fdif", "waveform", "weave", "xbr", "xmedian", "xstack", "yadif", "yadif_cuda", "yaepblur", "zoompan", "zscale", "hstack_vaapi", "vstack_vaapi", "xstack_vaapi", "pad_vaapi", "drawbox_vaapi", "concat"])
// min: None, max: None
// plain_property!(Vf: () = c"vf"; impl GetProperty + SetProperty);

plain_property!(SubFiles: Vec<CString> = c"sub-files"; impl GetProperty + SetProperty);

plain_property!(AudioFiles: Vec<CString> = c"audio-files"; impl GetProperty + SetProperty);

plain_property!(CoverArtFiles: Vec<CString> = c"cover-art-files"; impl GetProperty + SetProperty);

plain_property!(SubFilePaths: Vec<CString> = c"sub-file-paths"; impl GetProperty + SetProperty);

plain_property!(AudioFilePaths: Vec<CString> = c"audio-file-paths"; impl GetProperty + SetProperty);

plain_property!(ExternalFiles: Vec<CString> = c"external-files"; impl GetProperty + SetProperty);

plain_property!(AutoloadFiles: bool = c"autoload-files"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAuto {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "fuzzy")]
    Fuzzy,
    #[serde(rename = "all")]
    All,
}
plain_property!(SubAuto: Self = c"sub-auto"; impl GetProperty + SetProperty);

plain_property!(SubAutoExts: Vec<CString> = c"sub-auto-exts"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioFileAuto {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "fuzzy")]
    Fuzzy,
    #[serde(rename = "all")]
    All,
}
plain_property!(AudioFileAuto: Self = c"audio-file-auto"; impl GetProperty + SetProperty);

plain_property!(AudioExts: Vec<CString> = c"audio-exts"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoverArtAuto {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "fuzzy")]
    Fuzzy,
    #[serde(rename = "all")]
    All,
}
plain_property!(CoverArtAuto: Self = c"cover-art-auto"; impl GetProperty + SetProperty);

plain_property!(ImageExts: Vec<CString> = c"image-exts"; impl GetProperty + SetProperty);

plain_property!(CoverArtWhitelist: Vec<CString> = c"cover-art-whitelist"; impl GetProperty + SetProperty);

plain_property!(VideoExts: Vec<CString> = c"video-exts"; impl GetProperty + SetProperty);

plain_property!(ArchiveExts: Vec<CString> = c"archive-exts"; impl GetProperty + SetProperty);

plain_property!(PlaylistExts: Vec<CString> = c"playlist-exts"; impl GetProperty + SetProperty);

plain_property!(OsdBar: bool = c"osd-bar"; impl GetProperty + SetProperty);

plain_property!(AudioExclusive: bool = c"audio-exclusive"; impl GetProperty + SetProperty);

plain_property!(AudioFallbackToNull: bool = c"audio-fallback-to-null"; impl GetProperty + SetProperty);

plain_property!(AudioStreamSilence: bool = c"audio-stream-silence"; impl GetProperty + SetProperty);

plain_property!(AudioWaitOpen: f32 = c"audio-wait-open"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForceWindow {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "immediate")]
    Immediate,
}
plain_property!(ForceWindow: Self = c"force-window"; impl GetProperty + SetProperty);

plain_property!(VolumeMax: f32 = c"volume-max"; impl GetProperty + SetProperty);

plain_property!(Volume: f32 = c"volume"; impl GetProperty + SetProperty);

plain_property!(VolumeGainMax: f32 = c"volume-gain-max"; impl GetProperty + SetProperty);

plain_property!(VolumeGainMin: f32 = c"volume-gain-min"; impl GetProperty + SetProperty);

plain_property!(VolumeGain: f32 = c"volume-gain"; impl GetProperty + SetProperty);

plain_property!(Mute: bool = c"mute"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Replaygain {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "track")]
    Track,
    #[serde(rename = "album")]
    Album,
}
plain_property!(Replaygain: Self = c"replaygain"; impl GetProperty + SetProperty);

plain_property!(ReplaygainPreamp: f32 = c"replaygain-preamp"; impl GetProperty + SetProperty);

plain_property!(ReplaygainClip: bool = c"replaygain-clip"; impl GetProperty + SetProperty);

plain_property!(ReplaygainFallback: f32 = c"replaygain-fallback"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GaplessAudio {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "weak")]
    Weak,
}
plain_property!(GaplessAudio: Self = c"gapless-audio"; impl GetProperty + SetProperty);

plain_property!(Title: CString = c"title"; impl GetProperty + SetProperty);

plain_property!(ForceMediaTitle: CString = c"force-media-title"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorAutohide {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "always")]
    Always,
    #[serde(untagged)]
    AfterMs(i64),
}
plain_property!(CursorAutohide: Self = c"cursor-autohide"; impl GetProperty + SetProperty);

plain_property!(CursorAutohideFsOnly: bool = c"cursor-autohide-fs-only"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StopScreensaver {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "always")]
    Always,
}
plain_property!(StopScreensaver: Self = c"stop-screensaver"; impl GetProperty + SetProperty);

plain_property!(UseFiledirConf: bool = c"use-filedir-conf"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdLevel {
    #[serde(rename = "0")]
    Level0,
    #[serde(rename = "1")]
    Level1,
    #[serde(rename = "2")]
    Level2,
    #[serde(rename = "3")]
    Level3,
}
plain_property!(OsdLevel: Self = c"osd-level"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdOnSeek {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "bar")]
    Bar,
    #[serde(rename = "msg")]
    Msg,
    #[serde(rename = "msg-bar")]
    MsgBar,
}
plain_property!(OsdOnSeek: Self = c"osd-on-seek"; impl GetProperty + SetProperty);

plain_property!(OsdDuration: i64 = c"osd-duration"; impl GetProperty + SetProperty);

plain_property!(OsdFractions: bool = c"osd-fractions"; impl GetProperty + SetProperty);

plain_property!(Sstep: f64 = c"sstep"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Framedrop {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "vo")]
    Vo,
    #[serde(rename = "decoder")]
    Decoder,
    #[serde(rename = "decoder+vo")]
    DecoderPlusVo,
}
plain_property!(Framedrop: Self = c"framedrop"; impl GetProperty + SetProperty);

plain_property!(VideoLatencyHacks: bool = c"video-latency-hacks"; impl GetProperty + SetProperty);

plain_property!(Untimed: bool = c"untimed"; impl GetProperty + SetProperty);

plain_property!(StreamDump: CString = c"stream-dump"; impl GetProperty + SetProperty);

plain_property!(StopPlaybackOnInitFailure: bool = c"stop-playback-on-init-failure"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoopPlaylist {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "inf")]
    Inf,
    #[serde(rename = "force")]
    Force,
    #[serde(untagged)]
    Times(i64),
}
plain_property!(LoopPlaylist: Self = c"loop-playlist"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoopFile {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Times(i64),
}
plain_property!(LoopFile: Self = c"loop-file"; impl GetProperty + SetProperty);

plain_property!(ResumePlayback: bool = c"resume-playback"; impl GetProperty + SetProperty);

plain_property!(ResumePlaybackCheckMtime: bool = c"resume-playback-check-mtime"; impl GetProperty + SetProperty);

plain_property!(SavePositionOnQuit: bool = c"save-position-on-quit"; impl GetProperty + SetProperty);

plain_property!(WriteFilenameInWatchLaterConfig: bool = c"write-filename-in-watch-later-config"; impl GetProperty + SetProperty);

plain_property!(IgnorePathInWatchLaterConfig: bool = c"ignore-path-in-watch-later-config"; impl GetProperty + SetProperty);

plain_property!(WatchLaterDir: CString = c"watch-later-dir"; impl GetProperty + SetProperty);

plain_property!(WatchLaterOptions: Vec<CString> = c"watch-later-options"; impl GetProperty + SetProperty);

plain_property!(SaveWatchHistory: bool = c"save-watch-history"; impl GetProperty + SetProperty);

plain_property!(WatchHistoryPath: CString = c"watch-history-path"; impl GetProperty + SetProperty);

plain_property!(OrderedChapters: bool = c"ordered-chapters"; impl GetProperty + SetProperty);

plain_property!(OrderedChaptersFiles: CString = c"ordered-chapters-files"; impl GetProperty + SetProperty);

plain_property!(ChapterMergeThreshold: i64 = c"chapter-merge-threshold"; impl GetProperty + SetProperty);

plain_property!(ChapterSeekThreshold: f64 = c"chapter-seek-threshold"; impl GetProperty + SetProperty);

plain_property!(ChaptersFile: CString = c"chapters-file"; impl GetProperty + SetProperty);

plain_property!(MergeFiles: bool = c"merge-files"; impl GetProperty + SetProperty);

plain_property!(InitialAudioSync: bool = c"initial-audio-sync"; impl GetProperty + SetProperty);

plain_property!(VideoSyncMaxVideoChange: f64 = c"video-sync-max-video-change"; impl GetProperty + SetProperty);

plain_property!(VideoSyncMaxAudioChange: f64 = c"video-sync-max-audio-change"; impl GetProperty + SetProperty);

plain_property!(VideoSyncMaxFactor: i64 = c"video-sync-max-factor"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HrSeek {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "absolute")]
    Absolute,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "default")]
    Default,
}
plain_property!(HrSeek: Self = c"hr-seek"; impl GetProperty + SetProperty);

plain_property!(HrSeekDemuxerOffset: f32 = c"hr-seek-demuxer-offset"; impl GetProperty + SetProperty);

plain_property!(HrSeekFramedrop: bool = c"hr-seek-framedrop"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Autosync {
    #[serde(rename = "no")]
    No,
    #[serde(untagged)]
    Factor(i64),
}
plain_property!(Autosync: Self = c"autosync"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TermOsd {
    #[serde(rename = "force")]
    Force,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
}
plain_property!(TermOsd: Self = c"term-osd"; impl GetProperty + SetProperty);

plain_property!(TermOsdBar: bool = c"term-osd-bar"; impl GetProperty + SetProperty);

plain_property!(TermOsdBarChars: CString = c"term-osd-bar-chars"; impl GetProperty + SetProperty);

plain_property!(TermTitle: CString = c"term-title"; impl GetProperty + SetProperty);

plain_property!(TermPlayingMsg: CString = c"term-playing-msg"; impl GetProperty + SetProperty);

plain_property!(OsdPlayingMsg: CString = c"osd-playing-msg"; impl GetProperty + SetProperty);

plain_property!(OsdPlayingMsgDuration: i64 = c"osd-playing-msg-duration"; impl GetProperty + SetProperty);

plain_property!(TermStatusMsg: CString = c"term-status-msg"; impl GetProperty + SetProperty);

plain_property!(OsdStatusMsg: CString = c"osd-status-msg"; impl GetProperty + SetProperty);

plain_property!(OsdMsg1: CString = c"osd-msg1"; impl GetProperty + SetProperty);

plain_property!(OsdMsg2: CString = c"osd-msg2"; impl GetProperty + SetProperty);

plain_property!(OsdMsg3: CString = c"osd-msg3"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdPlaylistEntry {
    #[serde(rename = "title")]
    Title,
    #[serde(rename = "filename")]
    Filename,
    #[serde(rename = "both")]
    Both,
}
plain_property!(OsdPlaylistEntry: Self = c"osd-playlist-entry"; impl GetProperty + SetProperty);

plain_property!(VideoOsd: bool = c"video-osd"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Idle {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "once")]
    Once,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(Idle: Self = c"idle"; impl GetProperty + SetProperty);

plain_property!(InputCommands: Vec<CString> = c"input-commands"; impl GetProperty + SetProperty);

plain_property!(InputTerminal: bool = c"input-terminal"; impl GetProperty + SetProperty);

plain_property!(InputIpcServer: CString = c"input-ipc-server"; impl GetProperty + SetProperty);

plain_property!(InputIpcClient: CString = c"input-ipc-client"; impl GetProperty + SetProperty);

plain_property!(ScreenshotTemplate: CString = c"screenshot-template"; impl GetProperty + SetProperty);

plain_property!(ScreenshotDir: CString = c"screenshot-dir"; impl GetProperty + SetProperty);

plain_property!(ScreenshotSw: bool = c"screenshot-sw"; impl GetProperty + SetProperty);

plain_property!(InputBuiltinDragAndDrop: bool = c"input-builtin-drag-and-drop"; impl GetProperty + SetProperty);

plain_property!(DvdDevice: CString = c"dvd-device"; impl GetProperty + SetProperty);

plain_property!(DvdSpeed: i64 = c"dvd-speed"; impl GetProperty + SetProperty);

plain_property!(DvdAngle: i64 = c"dvd-angle"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DvdRegion {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Code(i64),
}
plain_property!(DvdRegion: Self = c"dvd-region"; impl GetProperty + SetProperty);

plain_property!(BlurayDevice: CString = c"bluray-device"; impl GetProperty + SetProperty);

plain_property!(BlurayKeyFile: CString = c"bluray-key-file"; impl GetProperty + SetProperty);

plain_property!(BlurayAngle: i64 = c"bluray-angle"; impl GetProperty + SetProperty);

plain_property!(BlurayMinTitleLength: i64 = c"bluray-min-title-length"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlurayRegion {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "a")]
    A,
    #[serde(rename = "b")]
    B,
    #[serde(rename = "c")]
    C,
}
plain_property!(BlurayRegion: Self = c"bluray-region"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlurayUoRestriction {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "relaxed")]
    Relaxed,
    #[serde(rename = "safe")]
    Safe,
    #[serde(rename = "compliant")]
    Compliant,
}
plain_property!(BlurayUoRestriction: Self = c"bluray-uo-restriction"; impl GetProperty + SetProperty);

plain_property!(DvbinProg: CString = c"dvbin-prog"; impl GetProperty + SetProperty);

plain_property!(DvbinCard: i64 = c"dvbin-card"; impl GetProperty + SetProperty);

plain_property!(DvbinTimeout: f32 = c"dvbin-timeout"; impl GetProperty + SetProperty);

plain_property!(DvbinFile: CString = c"dvbin-file"; impl GetProperty + SetProperty);

plain_property!(DvbinFullTransponder: bool = c"dvbin-full-transponder"; impl GetProperty + SetProperty);

plain_property!(DvbinChannelSwitchOffset: i64 = c"dvbin-channel-switch-offset"; impl GetProperty + SetProperty);

plain_property!(HttpHeaderFields: Vec<CString> = c"http-header-fields"; impl GetProperty + SetProperty);

plain_property!(UserAgent: CString = c"user-agent"; impl GetProperty + SetProperty);

plain_property!(Referrer: CString = c"referrer"; impl GetProperty + SetProperty);

plain_property!(Cookies: bool = c"cookies"; impl GetProperty + SetProperty);

plain_property!(CookiesFile: CString = c"cookies-file"; impl GetProperty + SetProperty);

plain_property!(TlsVerify: bool = c"tls-verify"; impl GetProperty + SetProperty);

plain_property!(TlsCaFile: CString = c"tls-ca-file"; impl GetProperty + SetProperty);

plain_property!(TlsCertFile: CString = c"tls-cert-file"; impl GetProperty + SetProperty);

plain_property!(TlsKeyFile: CString = c"tls-key-file"; impl GetProperty + SetProperty);

plain_property!(NetworkTimeout: f64 = c"network-timeout"; impl GetProperty + SetProperty);

plain_property!(HttpProxy: CString = c"http-proxy"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(StreamLavfO: () = c"stream-lavf-o"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deinterlace {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(Deinterlace: Self = c"deinterlace"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeinterlaceFieldParity {
    #[serde(rename = "tff")]
    Tff,
    #[serde(rename = "bff")]
    Bff,
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(DeinterlaceFieldParity: Self = c"deinterlace-field-parity"; impl GetProperty + SetProperty);

plain_property!(CorrectPts: bool = c"correct-pts"; impl GetProperty + SetProperty);

plain_property!(ContainerFpsOverride: f64 = c"container-fps-override"; impl GetProperty + SetProperty);

plain_property!(Ad: CString = c"ad"; impl GetProperty + SetProperty);

plain_property!(Vd: CString = c"vd"; impl GetProperty + SetProperty);

plain_property!(AudioSpdif: CString = c"audio-spdif"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoRotate {
    #[serde(rename = "no")]
    No,
    #[serde(untagged)]
    Degrees(i64),
}
plain_property!(VideoRotate: Self = c"video-rotate"; impl GetProperty + SetProperty);

plain_property!(VideoAspectOverride: f64 = c"video-aspect-override"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoAspectMethod {
    #[serde(rename = "bitstream")]
    Bitstream,
    #[serde(rename = "container")]
    Container,
    #[serde(rename = "ignore")]
    Ignore,
}
plain_property!(VideoAspectMethod: Self = c"video-aspect-method"; impl GetProperty + SetProperty);

plain_property!(VideoReversalBuffer: i64 = c"video-reversal-buffer"; impl GetProperty + SetProperty);

plain_property!(AudioReversalBuffer: i64 = c"audio-reversal-buffer"; impl GetProperty + SetProperty);

plain_property!(VdQueueEnable: bool = c"vd-queue-enable"; impl GetProperty + SetProperty);

plain_property!(VdQueueMaxSecs: f64 = c"vd-queue-max-secs"; impl GetProperty + SetProperty);

plain_property!(VdQueueMaxBytes: i64 = c"vd-queue-max-bytes"; impl GetProperty + SetProperty);

plain_property!(VdQueueMaxSamples: i64 = c"vd-queue-max-samples"; impl GetProperty + SetProperty);

plain_property!(AdQueueEnable: bool = c"ad-queue-enable"; impl GetProperty + SetProperty);

plain_property!(AdQueueMaxSecs: f64 = c"ad-queue-max-secs"; impl GetProperty + SetProperty);

plain_property!(AdQueueMaxBytes: i64 = c"ad-queue-max-bytes"; impl GetProperty + SetProperty);

plain_property!(AdQueueMaxSamples: i64 = c"ad-queue-max-samples"; impl GetProperty + SetProperty);

plain_property!(VdLavcFast: bool = c"vd-lavc-fast"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcFilmGrain {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "cpu")]
    Cpu,
    #[serde(rename = "gpu")]
    Gpu,
}
plain_property!(VdLavcFilmGrain: Self = c"vd-lavc-film-grain"; impl GetProperty + SetProperty);

plain_property!(VdLavcShowAll: bool = c"vd-lavc-show-all"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcSkiploopfilter {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}
plain_property!(VdLavcSkiploopfilter: Self = c"vd-lavc-skiploopfilter"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcSkipidct {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}
plain_property!(VdLavcSkipidct: Self = c"vd-lavc-skipidct"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcSkipframe {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}
plain_property!(VdLavcSkipframe: Self = c"vd-lavc-skipframe"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcFramedrop {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}
plain_property!(VdLavcFramedrop: Self = c"vd-lavc-framedrop"; impl GetProperty + SetProperty);

plain_property!(VdLavcThreads: i64 = c"vd-lavc-threads"; impl GetProperty + SetProperty);

plain_property!(VdLavcBitexact: bool = c"vd-lavc-bitexact"; impl GetProperty + SetProperty);

plain_property!(VdLavcAssumeOldX264: bool = c"vd-lavc-assume-old-x264"; impl GetProperty + SetProperty);

plain_property!(VdLavcCheckHwProfile: bool = c"vd-lavc-check-hw-profile"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(VdLavcO: () = c"vd-lavc-o"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcDr {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(VdLavcDr: Self = c"vd-lavc-dr"; impl GetProperty + SetProperty);

plain_property!(VdApplyCropping: bool = c"vd-apply-cropping"; impl GetProperty + SetProperty);

plain_property!(AdLavcAc3Drc: f32 = c"ad-lavc-ac3drc"; impl GetProperty + SetProperty);

plain_property!(AdLavcDownmix: bool = c"ad-lavc-downmix"; impl GetProperty + SetProperty);

plain_property!(AdLavcThreads: i64 = c"ad-lavc-threads"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(AdLavcO: () = c"ad-lavc-o"; impl GetProperty + SetProperty);

plain_property!(Hwdec: Vec<CString> = c"hwdec"; impl GetProperty + SetProperty);

plain_property!(HwdecCodecs: CString = c"hwdec-codecs"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HwdecExtraFrames {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Frames(i64),
}
plain_property!(HwdecExtraFrames: Self = c"hwdec-extra-frames"; impl GetProperty + SetProperty);

// FIXME
// type: Image format
// default_value: Some(String("no"))
// choices: None
// min: None, max: None
// plain_property!(HwdecImageFormat: () = c"hwdec-image-format"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HwdecSoftwareFallback {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(untagged)]
    AfterFrames(i64),
}
plain_property!(HwdecSoftwareFallback: Self = c"hwdec-software-fallback"; impl GetProperty + SetProperty);

plain_property!(HwdecThreads: i64 = c"hwdec-threads"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfProbesize: i64 = c"demuxer-lavf-probesize"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerLavfProbeInfo {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "nostreams")]
    Nostreams,
}
plain_property!(DemuxerLavfProbeInfo: Self = c"demuxer-lavf-probe-info"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfFormat: CString = c"demuxer-lavf-format"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfAnalyzeduration: f32 = c"demuxer-lavf-analyzeduration"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfBuffersize: i64 = c"demuxer-lavf-buffersize"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfAllowMimetype: bool = c"demuxer-lavf-allow-mimetype"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfProbescore: i64 = c"demuxer-lavf-probescore"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfHacks: bool = c"demuxer-lavf-hacks"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(DemuxerLavfO: () = c"demuxer-lavf-o"; impl GetProperty + SetProperty);

plain_property!(SubCodepage: CString = c"sub-codepage"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RtspTransport {
    #[serde(rename = "lavf")]
    Lavf,
    #[serde(rename = "udp")]
    Udp,
    #[serde(rename = "tcp")]
    Tcp,
    #[serde(rename = "http")]
    Http,
    #[serde(rename = "udp_multicast")]
    UdpMulticast,
}
plain_property!(RtspTransport: Self = c"rtsp-transport"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerLavfLinearizeTimestamps {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(DemuxerLavfLinearizeTimestamps: Self = c"demuxer-lavf-linearize-timestamps"; impl GetProperty + SetProperty);

plain_property!(DemuxerLavfPropagateOpts: bool = c"demuxer-lavf-propagate-opts"; impl GetProperty + SetProperty);

// FIXME
// type: Audio channels or channel map
// default_value: Some(String("stereo"))
// choices: None
// min: None, max: None
// plain_property!(DemuxerRawaudioChannels: () = c"demuxer-rawaudio-channels"; impl GetProperty + SetProperty);

plain_property!(DemuxerRawaudioRate: i64 = c"demuxer-rawaudio-rate"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerRawaudioFormat {
    #[serde(rename = "u8")]
    U8,
    #[serde(rename = "s8")]
    S8,
    #[serde(rename = "u16le")]
    U16Le,
    #[serde(rename = "u16be")]
    U16Be,
    #[serde(rename = "s16le")]
    S16Le,
    #[serde(rename = "s16be")]
    S16Be,
    #[serde(rename = "u24le")]
    U24Le,
    #[serde(rename = "u24be")]
    U24Be,
    #[serde(rename = "s24le")]
    S24Le,
    #[serde(rename = "s24be")]
    S24Be,
    #[serde(rename = "u32le")]
    U32Le,
    #[serde(rename = "u32be")]
    U32Be,
    #[serde(rename = "s32le")]
    S32Le,
    #[serde(rename = "s32be")]
    S32Be,
    #[serde(rename = "floatle")]
    Floatle,
    #[serde(rename = "floatbe")]
    Floatbe,
    #[serde(rename = "doublele")]
    Doublele,
    #[serde(rename = "doublebe")]
    Doublebe,
    #[serde(rename = "u16")]
    U16,
    #[serde(rename = "s16")]
    S16,
    #[serde(rename = "u24")]
    U24,
    #[serde(rename = "s24")]
    S24,
    #[serde(rename = "u32")]
    U32,
    #[serde(rename = "s32")]
    S32,
    #[serde(rename = "float")]
    Float,
    #[serde(rename = "double")]
    Double,
}
plain_property!(DemuxerRawaudioFormat: Self = c"demuxer-rawaudio-format"; impl GetProperty + SetProperty);

plain_property!(DemuxerRawvideoW: i64 = c"demuxer-rawvideo-w"; impl GetProperty + SetProperty);

plain_property!(DemuxerRawvideoH: i64 = c"demuxer-rawvideo-h"; impl GetProperty + SetProperty);

// FIXME
// type: FourCC
// default_value: Some(String("30323449"))
// choices: None
// min: None, max: None
// plain_property!(DemuxerRawvideoFormat: () = c"demuxer-rawvideo-format"; impl GetProperty + SetProperty);

// FIXME
// type: Image format
// default_value: Some(String("no"))
// choices: None
// min: None, max: None
// plain_property!(DemuxerRawvideoMpFormat: () = c"demuxer-rawvideo-mp-format"; impl GetProperty + SetProperty);

plain_property!(DemuxerRawvideoCodec: CString = c"demuxer-rawvideo-codec"; impl GetProperty + SetProperty);

plain_property!(DemuxerRawvideoFps: f32 = c"demuxer-rawvideo-fps"; impl GetProperty + SetProperty);

plain_property!(DemuxerRawvideoSize: i64 = c"demuxer-rawvideo-size"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectoryMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "lazy")]
    Lazy,
    #[serde(rename = "recursive")]
    Recursive,
    #[serde(rename = "ignore")]
    Ignore,
}
plain_property!(DirectoryMode: Self = c"directory-mode"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerMkvSubtitlePreroll {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "index")]
    Index,
}
plain_property!(DemuxerMkvSubtitlePreroll: Self = c"demuxer-mkv-subtitle-preroll"; impl GetProperty + SetProperty);

plain_property!(DemuxerMkvSubtitlePrerollSecs: f64 = c"demuxer-mkv-subtitle-preroll-secs"; impl GetProperty + SetProperty);

plain_property!(DemuxerMkvSubtitlePrerollSecsIndex: f64 = c"demuxer-mkv-subtitle-preroll-secs-index"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerMkvProbeVideoDuration {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "full")]
    Full,
}
plain_property!(DemuxerMkvProbeVideoDuration: Self = c"demuxer-mkv-probe-video-duration"; impl GetProperty + SetProperty);

plain_property!(DemuxerMkvProbeStartTime: bool = c"demuxer-mkv-probe-start-time"; impl GetProperty + SetProperty);

plain_property!(DemuxerMkvCropCompat: bool = c"demuxer-mkv-crop-compat"; impl GetProperty + SetProperty);

plain_property!(SubFps: f32 = c"sub-fps"; impl GetProperty + SetProperty);

plain_property!(SubSpeed: f32 = c"sub-speed"; impl GetProperty + SetProperty);

plain_property!(SubForcedEventsOnly: bool = c"sub-forced-events-only"; impl GetProperty + SetProperty);

plain_property!(StretchDvdSubs: bool = c"stretch-dvd-subs"; impl GetProperty + SetProperty);

plain_property!(StretchImageSubsToScreen: bool = c"stretch-image-subs-to-screen"; impl GetProperty + SetProperty);

plain_property!(ImageSubsVideoResolution: bool = c"image-subs-video-resolution"; impl GetProperty + SetProperty);

plain_property!(SubFixTiming: bool = c"sub-fix-timing"; impl GetProperty + SetProperty);

plain_property!(SubFixTimingThreshold: i64 = c"sub-fix-timing-threshold"; impl GetProperty + SetProperty);

plain_property!(SubFixTimingKeep: i64 = c"sub-fix-timing-keep"; impl GetProperty + SetProperty);

plain_property!(SubStretchDurations: bool = c"sub-stretch-durations"; impl GetProperty + SetProperty);

plain_property!(SubGauss: f32 = c"sub-gauss"; impl GetProperty + SetProperty);

plain_property!(SubGray: bool = c"sub-gray"; impl GetProperty + SetProperty);

plain_property!(SubAss: bool = c"sub-ass"; impl GetProperty + SetProperty);

plain_property!(SubScaleSigns: bool = c"sub-scale-signs"; impl GetProperty + SetProperty);

plain_property!(SubLineSpacing: f32 = c"sub-line-spacing"; impl GetProperty + SetProperty);

plain_property!(SubUseMargins: bool = c"sub-use-margins"; impl GetProperty + SetProperty);

plain_property!(SubAssForceMargins: bool = c"sub-ass-force-margins"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAssVsfilterColorCompat {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "basic")]
    Basic,
    #[serde(rename = "full")]
    Full,
    #[serde(rename = "force-601")]
    Force601,
}
plain_property!(SubAssVsfilterColorCompat: Self = c"sub-ass-vsfilter-color-compat"; impl GetProperty + SetProperty);

plain_property!(SubVsfilterBidiCompat: bool = c"sub-vsfilter-bidi-compat"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAssUseVideoData {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "aspect-ratio")]
    AspectRatio,
    #[serde(rename = "all")]
    All,
}
plain_property!(SubAssUseVideoData: Self = c"sub-ass-use-video-data"; impl GetProperty + SetProperty);

plain_property!(SubAssVideoAspectOverride: f64 = c"sub-ass-video-aspect-override"; impl GetProperty + SetProperty);

plain_property!(Embeddedfonts: bool = c"embeddedfonts"; impl GetProperty + SetProperty);

plain_property!(SubAssStyleOverrides: Vec<CString> = c"sub-ass-style-overrides"; impl GetProperty + SetProperty);

plain_property!(SubAssStyles: CString = c"sub-ass-styles"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubHinting {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "native")]
    Native,
}
plain_property!(SubHinting: Self = c"sub-hinting"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubShaper {
    #[serde(rename = "simple")]
    Simple,
    #[serde(rename = "complex")]
    Complex,
}
plain_property!(SubShaper: Self = c"sub-shaper"; impl GetProperty + SetProperty);

plain_property!(SubAssPruneDelay: f64 = c"sub-ass-prune-delay"; impl GetProperty + SetProperty);

plain_property!(SubAssJustify: bool = c"sub-ass-justify"; impl GetProperty + SetProperty);

plain_property!(SubScaleByWindow: bool = c"sub-scale-by-window"; impl GetProperty + SetProperty);

plain_property!(SubScaleWithWindow: bool = c"sub-scale-with-window"; impl GetProperty + SetProperty);

plain_property!(SubAssScaleWithWindow: bool = c"sub-ass-scale-with-window"; impl GetProperty + SetProperty);

plain_property!(SubClearOnSeek: bool = c"sub-clear-on-seek"; impl GetProperty + SetProperty);

plain_property!(TeletextPage: i64 = c"teletext-page"; impl GetProperty + SetProperty);

plain_property!(SubPastVideoEnd: bool = c"sub-past-video-end"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(SubLavcO: () = c"sub-lavc-o"; impl GetProperty + SetProperty);

plain_property!(SubGlyphLimit: i64 = c"sub-glyph-limit"; impl GetProperty + SetProperty);

plain_property!(SubBitmapMaxSize: i64 = c"sub-bitmap-max-size"; impl GetProperty + SetProperty);

plain_property!(SubFont: CString = c"sub-font"; impl GetProperty + SetProperty);

plain_property!(SubFontSize: f32 = c"sub-font-size"; impl GetProperty + SetProperty);

plain_property!(SubColor: Color = c"sub-color"; impl GetProperty + SetProperty);

plain_property!(SubOutlineColor: Color = c"sub-outline-color"; impl GetProperty + SetProperty);

plain_property!(SubBackColor: Color = c"sub-back-color"; impl GetProperty + SetProperty);

plain_property!(SubOutlineSize: f32 = c"sub-outline-size"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubBorderStyle {
    #[serde(rename = "outline-and-shadow")]
    OutlineAndShadow,
    #[serde(rename = "opaque-box")]
    OpaqueBox,
    #[serde(rename = "background-box")]
    BackgroundBox,
}
plain_property!(SubBorderStyle: Self = c"sub-border-style"; impl GetProperty + SetProperty);

plain_property!(SubShadowOffset: f32 = c"sub-shadow-offset"; impl GetProperty + SetProperty);

plain_property!(SubSpacing: f32 = c"sub-spacing"; impl GetProperty + SetProperty);

plain_property!(SubMarginX: i64 = c"sub-margin-x"; impl GetProperty + SetProperty);

plain_property!(SubMarginY: i64 = c"sub-margin-y"; impl GetProperty + SetProperty);

plain_property!(SubMarginYOffset: i64 = c"sub-margin-y-offset"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAlignX {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}
plain_property!(SubAlignX: Self = c"sub-align-x"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAlignY {
    #[serde(rename = "top")]
    Top,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "bottom")]
    Bottom,
}
plain_property!(SubAlignY: Self = c"sub-align-y"; impl GetProperty + SetProperty);

plain_property!(SubBlur: f32 = c"sub-blur"; impl GetProperty + SetProperty);

plain_property!(SubBold: bool = c"sub-bold"; impl GetProperty + SetProperty);

plain_property!(SubItalic: bool = c"sub-italic"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubJustify {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}
plain_property!(SubJustify: Self = c"sub-justify"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubFontProvider {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "fontconfig")]
    Fontconfig,
}
plain_property!(SubFontProvider: Self = c"sub-font-provider"; impl GetProperty + SetProperty);

plain_property!(SubFontsDir: CString = c"sub-fonts-dir"; impl GetProperty + SetProperty);

plain_property!(SubDelay: f64 = c"sub-delay"; impl GetProperty + SetProperty);

plain_property!(SecondarySubDelay: f64 = c"secondary-sub-delay"; impl GetProperty + SetProperty);

plain_property!(SubPos: f32 = c"sub-pos"; impl GetProperty + SetProperty);

plain_property!(SecondarySubPos: f32 = c"secondary-sub-pos"; impl GetProperty + SetProperty);

plain_property!(SubScale: f32 = c"sub-scale"; impl GetProperty + SetProperty);

plain_property!(SecondarySubScale: f32 = c"secondary-sub-scale"; impl GetProperty + SetProperty);

plain_property!(SubVisibility: bool = c"sub-visibility"; impl GetProperty + SetProperty);

plain_property!(SecondarySubVisibility: bool = c"secondary-sub-visibility"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAssOverride {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "force")]
    Force,
    #[serde(rename = "strip")]
    Strip,
}
plain_property!(SubAssOverride: Self = c"sub-ass-override"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondarySubAssOverride {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "force")]
    Force,
    #[serde(rename = "strip")]
    Strip,
}
plain_property!(SecondarySubAssOverride: Self = c"secondary-sub-ass-override"; impl GetProperty + SetProperty);

plain_property!(SubFilterSdh: bool = c"sub-filter-sdh"; impl GetProperty + SetProperty);

plain_property!(SubFilterSdhHarder: bool = c"sub-filter-sdh-harder"; impl GetProperty + SetProperty);

plain_property!(SubFilterSdhEnclosures: Vec<CString> = c"sub-filter-sdh-enclosures"; impl GetProperty + SetProperty);

plain_property!(SubFilterRegexEnable: bool = c"sub-filter-regex-enable"; impl GetProperty + SetProperty);

plain_property!(SubFilterRegexPlain: bool = c"sub-filter-regex-plain"; impl GetProperty + SetProperty);

plain_property!(SubFilterRegex: Vec<CString> = c"sub-filter-regex"; impl GetProperty + SetProperty);

plain_property!(SubFilterJsre: Vec<CString> = c"sub-filter-jsre"; impl GetProperty + SetProperty);

plain_property!(SubFilterRegexWarn: bool = c"sub-filter-regex-warn"; impl GetProperty + SetProperty);

plain_property!(OsdScale: f32 = c"osd-scale"; impl GetProperty + SetProperty);

plain_property!(OsdScaleByWindow: bool = c"osd-scale-by-window"; impl GetProperty + SetProperty);

plain_property!(OsdSelectedColor: Color = c"osd-selected-color"; impl GetProperty + SetProperty);

plain_property!(OsdSelectedOutlineColor: Color = c"osd-selected-outline-color"; impl GetProperty + SetProperty);

plain_property!(ForceRgbaOsdRendering: bool = c"force-rgba-osd-rendering"; impl GetProperty + SetProperty);

plain_property!(OsdPruneDelay: f64 = c"osd-prune-delay"; impl GetProperty + SetProperty);

plain_property!(OsdGlyphLimit: i64 = c"osd-glyph-limit"; impl GetProperty + SetProperty);

plain_property!(OsdBitmapMaxSize: i64 = c"osd-bitmap-max-size"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdShaper {
    #[serde(rename = "simple")]
    Simple,
    #[serde(rename = "complex")]
    Complex,
}
plain_property!(OsdShaper: Self = c"osd-shaper"; impl GetProperty + SetProperty);

plain_property!(OsdFont: CString = c"osd-font"; impl GetProperty + SetProperty);

plain_property!(OsdFontSize: f32 = c"osd-font-size"; impl GetProperty + SetProperty);

plain_property!(OsdColor: Color = c"osd-color"; impl GetProperty + SetProperty);

plain_property!(OsdOutlineColor: Color = c"osd-outline-color"; impl GetProperty + SetProperty);

plain_property!(OsdBackColor: Color = c"osd-back-color"; impl GetProperty + SetProperty);

plain_property!(OsdOutlineSize: f32 = c"osd-outline-size"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdBorderStyle {
    #[serde(rename = "outline-and-shadow")]
    OutlineAndShadow,
    #[serde(rename = "opaque-box")]
    OpaqueBox,
    #[serde(rename = "background-box")]
    BackgroundBox,
}
plain_property!(OsdBorderStyle: Self = c"osd-border-style"; impl GetProperty + SetProperty);

plain_property!(OsdShadowOffset: f32 = c"osd-shadow-offset"; impl GetProperty + SetProperty);

plain_property!(OsdSpacing: f32 = c"osd-spacing"; impl GetProperty + SetProperty);

plain_property!(OsdMarginX: i64 = c"osd-margin-x"; impl GetProperty + SetProperty);

plain_property!(OsdMarginY: i64 = c"osd-margin-y"; impl GetProperty + SetProperty);

plain_property!(OsdMarginYOffset: i64 = c"osd-margin-y-offset"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdAlignX {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}
plain_property!(OsdAlignX: Self = c"osd-align-x"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdAlignY {
    #[serde(rename = "top")]
    Top,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "bottom")]
    Bottom,
}
plain_property!(OsdAlignY: Self = c"osd-align-y"; impl GetProperty + SetProperty);

plain_property!(OsdBlur: f32 = c"osd-blur"; impl GetProperty + SetProperty);

plain_property!(OsdBold: bool = c"osd-bold"; impl GetProperty + SetProperty);

plain_property!(OsdItalic: bool = c"osd-italic"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdJustify {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}
plain_property!(OsdJustify: Self = c"osd-justify"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdFontProvider {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "fontconfig")]
    Fontconfig,
}
plain_property!(OsdFontProvider: Self = c"osd-font-provider"; impl GetProperty + SetProperty);

plain_property!(OsdFontsDir: CString = c"osd-fonts-dir"; impl GetProperty + SetProperty);

plain_property!(OsdBarAlignX: f32 = c"osd-bar-align-x"; impl GetProperty + SetProperty);

plain_property!(OsdBarAlignY: f32 = c"osd-bar-align-y"; impl GetProperty + SetProperty);

plain_property!(OsdBarW: f32 = c"osd-bar-w"; impl GetProperty + SetProperty);

plain_property!(OsdBarH: f32 = c"osd-bar-h"; impl GetProperty + SetProperty);

plain_property!(OsdBarOutlineSize: f32 = c"osd-bar-outline-size"; impl GetProperty + SetProperty);

plain_property!(OsdBarMarkerScale: f32 = c"osd-bar-marker-scale"; impl GetProperty + SetProperty);

plain_property!(OsdBarMarkerMinSize: f32 = c"osd-bar-marker-min-size"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdBarMarkerStyle {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "line")]
    Line,
}
plain_property!(OsdBarMarkerStyle: Self = c"osd-bar-marker-style"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([]))
// choices: Some(["pipewire", "pulse", "alsa", "openal", "null", "pcm", "lavc"])
// min: None, max: None
// plain_property!(Ao: () = c"ao"; impl GetProperty + SetProperty);

plain_property!(AudioDevice: CString = c"audio-device"; impl GetProperty + SetProperty);

plain_property!(AudioClientName: CString = c"audio-client-name"; impl GetProperty + SetProperty);

plain_property!(AudioBuffer: f64 = c"audio-buffer"; impl GetProperty + SetProperty);

plain_property!(AudioSetMediaRole: bool = c"audio-set-media-role"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipewireBuffer {
    #[serde(rename = "native")]
    Native,
    #[serde(untagged)]
    Ms(i64),
}
plain_property!(PipewireBuffer: Self = c"pipewire-buffer"; impl GetProperty + SetProperty);

plain_property!(PipewireRemote: CString = c"pipewire-remote"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipewireVolumeMode {
    #[serde(rename = "channel")]
    Channel,
    #[serde(rename = "global")]
    Global,
}
plain_property!(PipewireVolumeMode: Self = c"pipewire-volume-mode"; impl GetProperty + SetProperty);

plain_property!(PulseHost: CString = c"pulse-host"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PulseBuffer {
    #[serde(rename = "native")]
    Native,
    #[serde(untagged)]
    Ms(i64),
}
plain_property!(PulseBuffer: Self = c"pulse-buffer"; impl GetProperty + SetProperty);

plain_property!(PulseLatencyHacks: bool = c"pulse-latency-hacks"; impl GetProperty + SetProperty);

plain_property!(PulseAllowSuspended: bool = c"pulse-allow-suspended"; impl GetProperty + SetProperty);

plain_property!(AlsaResample: bool = c"alsa-resample"; impl GetProperty + SetProperty);

plain_property!(AlsaMixerDevice: CString = c"alsa-mixer-device"; impl GetProperty + SetProperty);

plain_property!(AlsaMixerName: CString = c"alsa-mixer-name"; impl GetProperty + SetProperty);

plain_property!(AlsaMixerIndex: i64 = c"alsa-mixer-index"; impl GetProperty + SetProperty);

plain_property!(AlsaNonInterleaved: bool = c"alsa-non-interleaved"; impl GetProperty + SetProperty);

plain_property!(AlsaIgnoreChmap: bool = c"alsa-ignore-chmap"; impl GetProperty + SetProperty);

plain_property!(AlsaBufferTime: i64 = c"alsa-buffer-time"; impl GetProperty + SetProperty);

plain_property!(AlsaPeriods: i64 = c"alsa-periods"; impl GetProperty + SetProperty);

plain_property!(OpenalNumBuffers: i64 = c"openal-num-buffers"; impl GetProperty + SetProperty);

plain_property!(OpenalNumSamples: i64 = c"openal-num-samples"; impl GetProperty + SetProperty);

plain_property!(OpenalDirectChannels: bool = c"openal-direct-channels"; impl GetProperty + SetProperty);

plain_property!(AoNullUntimed: bool = c"ao-null-untimed"; impl GetProperty + SetProperty);

plain_property!(AoNullBuffer: f32 = c"ao-null-buffer"; impl GetProperty + SetProperty);

plain_property!(AoNullOutburst: i64 = c"ao-null-outburst"; impl GetProperty + SetProperty);

plain_property!(AoNullSpeed: f32 = c"ao-null-speed"; impl GetProperty + SetProperty);

plain_property!(AoNullLatency: f32 = c"ao-null-latency"; impl GetProperty + SetProperty);

plain_property!(AoNullBrokenEof: bool = c"ao-null-broken-eof"; impl GetProperty + SetProperty);

plain_property!(AoNullBrokenDelay: bool = c"ao-null-broken-delay"; impl GetProperty + SetProperty);

// FIXME
// type: Audio channels or channel map
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(AoNullChannelLayouts: () = c"ao-null-channel-layouts"; impl GetProperty + SetProperty);

// FIXME
// type: Audio format
// default_value: Some(String("no"))
// choices: None
// min: None, max: None
// plain_property!(AoNullFormat: () = c"ao-null-format"; impl GetProperty + SetProperty);

plain_property!(AoPcmFile: CString = c"ao-pcm-file"; impl GetProperty + SetProperty);

plain_property!(AoPcmWaveheader: bool = c"ao-pcm-waveheader"; impl GetProperty + SetProperty);

plain_property!(AoPcmAppend: bool = c"ao-pcm-append"; impl GetProperty + SetProperty);

plain_property!(Brightness: f32 = c"brightness"; impl GetProperty + SetProperty);

plain_property!(Saturation: f32 = c"saturation"; impl GetProperty + SetProperty);

plain_property!(Contrast: f32 = c"contrast"; impl GetProperty + SetProperty);

plain_property!(Hue: f32 = c"hue"; impl GetProperty + SetProperty);

plain_property!(Gamma: f32 = c"gamma"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoOutputLevels {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "limited")]
    Limited,
    #[serde(rename = "full")]
    Full,
}
plain_property!(VideoOutputLevels: Self = c"video-output-levels"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenshotFormat {
    #[serde(rename = "jpg")]
    Jpg,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jxl")]
    Jxl,
    #[serde(rename = "avif")]
    Avif,
}
plain_property!(ScreenshotFormat: Self = c"screenshot-format"; impl GetProperty + SetProperty);

plain_property!(ScreenshotJpegQuality: i64 = c"screenshot-jpeg-quality"; impl GetProperty + SetProperty);

plain_property!(ScreenshotJpegSourceChroma: bool = c"screenshot-jpeg-source-chroma"; impl GetProperty + SetProperty);

plain_property!(ScreenshotPngCompression: i64 = c"screenshot-png-compression"; impl GetProperty + SetProperty);

plain_property!(ScreenshotPngFilter: i64 = c"screenshot-png-filter"; impl GetProperty + SetProperty);

plain_property!(ScreenshotWebpLossless: bool = c"screenshot-webp-lossless"; impl GetProperty + SetProperty);

plain_property!(ScreenshotWebpQuality: i64 = c"screenshot-webp-quality"; impl GetProperty + SetProperty);

plain_property!(ScreenshotWebpCompression: i64 = c"screenshot-webp-compression"; impl GetProperty + SetProperty);

plain_property!(ScreenshotJxlDistance: f64 = c"screenshot-jxl-distance"; impl GetProperty + SetProperty);

plain_property!(ScreenshotJxlEffort: i64 = c"screenshot-jxl-effort"; impl GetProperty + SetProperty);

plain_property!(ScreenshotAvifEncoder: CString = c"screenshot-avif-encoder"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([("usage", String("allintra")), ("crf", String("0")), ("cpu-used", String("8"))]))
// choices: None
// min: None, max: None
// plain_property!(ScreenshotAvifOpts: () = c"screenshot-avif-opts"; impl GetProperty + SetProperty);

plain_property!(ScreenshotAvifPixfmt: CString = c"screenshot-avif-pixfmt"; impl GetProperty + SetProperty);

plain_property!(ScreenshotHighBitDepth: bool = c"screenshot-high-bit-depth"; impl GetProperty + SetProperty);

plain_property!(ScreenshotTagColorspace: bool = c"screenshot-tag-colorspace"; impl GetProperty + SetProperty);

plain_property!(AudioResampleFilterSize: i64 = c"audio-resample-filter-size"; impl GetProperty + SetProperty);

plain_property!(AudioResamplePhaseShift: i64 = c"audio-resample-phase-shift"; impl GetProperty + SetProperty);

plain_property!(AudioResampleLinear: bool = c"audio-resample-linear"; impl GetProperty + SetProperty);

plain_property!(AudioResampleCutoff: f64 = c"audio-resample-cutoff"; impl GetProperty + SetProperty);

plain_property!(AudioNormalizeDownmix: bool = c"audio-normalize-downmix"; impl GetProperty + SetProperty);

plain_property!(AudioResampleMaxOutputSize: f64 = c"audio-resample-max-output-size"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(AudioSwresampleO: () = c"audio-swresample-o"; impl GetProperty + SetProperty);

plain_property!(InputConf: CString = c"input-conf"; impl GetProperty + SetProperty);

plain_property!(InputArDelay: i64 = c"input-ar-delay"; impl GetProperty + SetProperty);

plain_property!(InputArRate: i64 = c"input-ar-rate"; impl GetProperty + SetProperty);

plain_property!(InputDefaultBindings: bool = c"input-default-bindings"; impl GetProperty + SetProperty);

plain_property!(InputBuiltinBindings: bool = c"input-builtin-bindings"; impl GetProperty + SetProperty);

plain_property!(InputBuiltinDragging: bool = c"input-builtin-dragging"; impl GetProperty + SetProperty);

plain_property!(InputTest: bool = c"input-test"; impl GetProperty + SetProperty);

plain_property!(InputDoubleclickTime: i64 = c"input-doubleclick-time"; impl GetProperty + SetProperty);

plain_property!(InputRightAltGr: bool = c"input-right-alt-gr"; impl GetProperty + SetProperty);

plain_property!(InputKeyFifoSize: i64 = c"input-key-fifo-size"; impl GetProperty + SetProperty);

plain_property!(InputCursor: bool = c"input-cursor"; impl GetProperty + SetProperty);

plain_property!(InputVoKeyboard: bool = c"input-vo-keyboard"; impl GetProperty + SetProperty);

plain_property!(InputMediaKeys: bool = c"input-media-keys"; impl GetProperty + SetProperty);

plain_property!(InputPreprocessWheel: bool = c"input-preprocess-wheel"; impl GetProperty + SetProperty);

plain_property!(InputTouchEmulateMouse: bool = c"input-touch-emulate-mouse"; impl GetProperty + SetProperty);

plain_property!(InputTabletEmulateMouse: bool = c"input-tablet-emulate-mouse"; impl GetProperty + SetProperty);

plain_property!(InputDraggingDeadzone: i64 = c"input-dragging-deadzone"; impl GetProperty + SetProperty);

plain_property!(WindowDragging: bool = c"window-dragging"; impl GetProperty + SetProperty);

plain_property!(ClipboardMonitor: bool = c"clipboard-monitor"; impl GetProperty + SetProperty);

plain_property!(ClipboardXwayland: bool = c"clipboard-xwayland"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([Map([("name", String("win32")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("mac")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("wayland")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("x11")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("vo")), ("enabled", Flag(true)), ("params", Map([]))])]))
// choices: Some(["wayland", "x11", "vo"])
// min: None, max: None
// plain_property!(ClipboardBackends: () = c"clipboard-backends"; impl GetProperty + SetProperty);

plain_property!(CurlEnabled: bool = c"curl-enabled"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurlHttpVersion {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "1.0")]
    V1_0,
    #[serde(rename = "1.1")]
    V1_1,
    #[serde(rename = "2")]
    V2,
    #[serde(rename = "2tls")]
    V2Tls,
    #[serde(rename = "2-prior-knowledge")]
    V2PriorKnowledge,
    #[serde(rename = "3")]
    V3,
    #[serde(rename = "3only")]
    V3Only,
}
plain_property!(CurlHttpVersion: Self = c"curl-http-version"; impl GetProperty + SetProperty);

plain_property!(CurlMaxRedirects: i64 = c"curl-max-redirects"; impl GetProperty + SetProperty);

plain_property!(CurlMaxRetries: i64 = c"curl-max-retries"; impl GetProperty + SetProperty);

plain_property!(CurlConnectTimeout: f64 = c"curl-connect-timeout"; impl GetProperty + SetProperty);

plain_property!(CurlBufferSize: i64 = c"curl-buffer-size"; impl GetProperty + SetProperty);

plain_property!(CurlMaxRequestSize: i64 = c"curl-max-request-size"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([]))
// choices: Some(["gpu-next", "gpu", "vdpau", "dmabuf-wayland", "wlshm", "vaapi", "x11", "libmpv", "null", "image", "tct", "caca", "drm", "kitty", "lavc"])
// min: None, max: None
// plain_property!(Vo: () = c"vo"; impl GetProperty + SetProperty);

plain_property!(TaskbarProgress: bool = c"taskbar-progress"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DragAndDrop {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "replace")]
    Replace,
    #[serde(rename = "append")]
    Append,
    #[serde(rename = "insert-next")]
    InsertNext,
}
plain_property!(DragAndDrop: Self = c"drag-and-drop"; impl GetProperty + SetProperty);

plain_property!(SnapWindow: bool = c"snap-window"; impl GetProperty + SetProperty);

plain_property!(Ontop: bool = c"ontop"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OntopLevel {
    #[serde(rename = "window")]
    Window,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "desktop")]
    Desktop,
    #[serde(untagged)]
    Level(i64),
}
plain_property!(OntopLevel: Self = c"ontop-level"; impl GetProperty + SetProperty);

plain_property!(Border: bool = c"border"; impl GetProperty + SetProperty);

plain_property!(TitleBar: bool = c"title-bar"; impl GetProperty + SetProperty);

plain_property!(OnAllWorkspaces: bool = c"on-all-workspaces"; impl GetProperty + SetProperty);

// FIXME
// type: Window geometry
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(Geometry: () = c"geometry"; impl GetProperty + SetProperty);

// FIXME
// type: Window size
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(Autofit: () = c"autofit"; impl GetProperty + SetProperty);

// FIXME
// type: Window size
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(AutofitLarger: () = c"autofit-larger"; impl GetProperty + SetProperty);

// FIXME
// type: Window size
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(AutofitSmaller: () = c"autofit-smaller"; impl GetProperty + SetProperty);

plain_property!(AutoWindowResize: bool = c"auto-window-resize"; impl GetProperty + SetProperty);

plain_property!(WindowScale: f64 = c"window-scale"; impl GetProperty + SetProperty);

plain_property!(WindowMinimized: bool = c"window-minimized"; impl GetProperty + SetProperty);

plain_property!(WindowMaximized: bool = c"window-maximized"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusOn {
    #[serde(rename = "never")]
    Never,
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "all")]
    All,
}
plain_property!(FocusOn: Self = c"focus-on"; impl GetProperty + SetProperty);

plain_property!(ForceRender: bool = c"force-render"; impl GetProperty + SetProperty);

plain_property!(ForceWindowPosition: bool = c"force-window-position"; impl GetProperty + SetProperty);

plain_property!(X11Name: CString = c"x11-name"; impl GetProperty + SetProperty);

plain_property!(WaylandAppId: CString = c"wayland-app-id"; impl GetProperty + SetProperty);

plain_property!(Monitoraspect: f32 = c"monitoraspect"; impl GetProperty + SetProperty);

plain_property!(Monitorpixelaspect: f32 = c"monitorpixelaspect"; impl GetProperty + SetProperty);

plain_property!(Fullscreen: bool = c"fullscreen"; impl GetProperty + SetProperty);

plain_property!(InputCursorPassthrough: bool = c"input-cursor-passthrough"; impl GetProperty + SetProperty);

plain_property!(NativeKeyrepeat: bool = c"native-keyrepeat"; impl GetProperty + SetProperty);

plain_property!(InputIme: bool = c"input-ime"; impl GetProperty + SetProperty);

plain_property!(Panscan: f32 = c"panscan"; impl GetProperty + SetProperty);

plain_property!(VideoZoom: f32 = c"video-zoom"; impl GetProperty + SetProperty);

plain_property!(VideoPanX: f32 = c"video-pan-x"; impl GetProperty + SetProperty);

plain_property!(VideoPanY: f32 = c"video-pan-y"; impl GetProperty + SetProperty);

plain_property!(VideoAlignX: f32 = c"video-align-x"; impl GetProperty + SetProperty);

plain_property!(VideoAlignY: f32 = c"video-align-y"; impl GetProperty + SetProperty);

plain_property!(VideoScaleX: f32 = c"video-scale-x"; impl GetProperty + SetProperty);

plain_property!(VideoScaleY: f32 = c"video-scale-y"; impl GetProperty + SetProperty);

plain_property!(VideoMarginRatioLeft: f32 = c"video-margin-ratio-left"; impl GetProperty + SetProperty);

plain_property!(VideoMarginRatioRight: f32 = c"video-margin-ratio-right"; impl GetProperty + SetProperty);

plain_property!(VideoMarginRatioTop: f32 = c"video-margin-ratio-top"; impl GetProperty + SetProperty);

plain_property!(VideoMarginRatioBottom: f32 = c"video-margin-ratio-bottom"; impl GetProperty + SetProperty);

// FIXME
// type: Video rect
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(VideoCrop: () = c"video-crop"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoUnscaled {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "downscale-big")]
    DownscaleBig,
}
plain_property!(VideoUnscaled: Self = c"video-unscaled"; impl GetProperty + SetProperty);

plain_property!(VideoRecenter: bool = c"video-recenter"; impl GetProperty + SetProperty);

plain_property!(Wid: i64 = c"wid"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Screen {
    #[serde(rename = "default")]
    Default,
    #[serde(untagged)]
    Index(i64),
}
plain_property!(Screen: Self = c"screen"; impl GetProperty + SetProperty);

plain_property!(ScreenName: CString = c"screen-name"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsScreen {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "current")]
    Current,
    #[serde(untagged)]
    Index(i64),
}
plain_property!(FsScreen: Self = c"fs-screen"; impl GetProperty + SetProperty);

plain_property!(FsScreenName: CString = c"fs-screen-name"; impl GetProperty + SetProperty);

plain_property!(Keepaspect: bool = c"keepaspect"; impl GetProperty + SetProperty);

plain_property!(KeepaspectWindow: bool = c"keepaspect-window"; impl GetProperty + SetProperty);

plain_property!(HidpiWindowScale: bool = c"hidpi-window-scale"; impl GetProperty + SetProperty);

plain_property!(NativeFs: bool = c"native-fs"; impl GetProperty + SetProperty);

plain_property!(NativeTouch: bool = c"native-touch"; impl GetProperty + SetProperty);

plain_property!(ShowInTaskbar: bool = c"show-in-taskbar"; impl GetProperty + SetProperty);

plain_property!(DisplayFpsOverride: f64 = c"display-fps-override"; impl GetProperty + SetProperty);

plain_property!(VideoTimingOffset: f64 = c"video-timing-offset"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoSync {
    #[serde(rename = "audio")]
    Audio,
    #[serde(rename = "display-resample")]
    DisplayResample,
    #[serde(rename = "display-resample-vdrop")]
    DisplayResampleVdrop,
    #[serde(rename = "display-resample-desync")]
    DisplayResampleDesync,
    #[serde(rename = "display-tempo")]
    DisplayTempo,
    #[serde(rename = "display-adrop")]
    DisplayAdrop,
    #[serde(rename = "display-vdrop")]
    DisplayVdrop,
    #[serde(rename = "display-desync")]
    DisplayDesync,
    #[serde(rename = "desync")]
    Desync,
}
plain_property!(VideoSync: Self = c"video-sync"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum X11Netwm {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(X11Netwm: Self = c"x11-netwm"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum X11BypassCompositor {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "fs-only")]
    FsOnly,
    #[serde(rename = "never")]
    Never,
}
plain_property!(X11BypassCompositor: Self = c"x11-bypass-compositor"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum X11Present {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(X11Present: Self = c"x11-present"; impl GetProperty + SetProperty);

plain_property!(X11WidTitle: bool = c"x11-wid-title"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandConfigureBounds {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(WaylandConfigureBounds: Self = c"wayland-configure-bounds"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandContentType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "photo")]
    Photo,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "game")]
    Game,
}
plain_property!(WaylandContentType: Self = c"wayland-content-type"; impl GetProperty + SetProperty);

plain_property!(WaylandDisableVsync: bool = c"wayland-disable-vsync"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandInternalVsync {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(WaylandInternalVsync: Self = c"wayland-internal-vsync"; impl GetProperty + SetProperty);

plain_property!(WaylandEdgePixelsPointer: i64 = c"wayland-edge-pixels-pointer"; impl GetProperty + SetProperty);

plain_property!(WaylandEdgePixelsTouch: i64 = c"wayland-edge-pixels-touch"; impl GetProperty + SetProperty);

plain_property!(WaylandPresent: bool = c"wayland-present"; impl GetProperty + SetProperty);

plain_property!(WaylandSession: CString = c"wayland-session"; impl GetProperty + SetProperty);

plain_property!(SwapchainDepth: i64 = c"swapchain-depth"; impl GetProperty + SetProperty);

plain_property!(VoVdpauChromaDeint: bool = c"vo-vdpau-chroma-deint"; impl GetProperty + SetProperty);

plain_property!(VoVdpauPullup: bool = c"vo-vdpau-pullup"; impl GetProperty + SetProperty);

plain_property!(VoVdpauDenoise: f32 = c"vo-vdpau-denoise"; impl GetProperty + SetProperty);

plain_property!(VoVdpauSharpen: f32 = c"vo-vdpau-sharpen"; impl GetProperty + SetProperty);

plain_property!(VoVdpauHqscaling: i64 = c"vo-vdpau-hqscaling"; impl GetProperty + SetProperty);

plain_property!(VoVdpauFps: f64 = c"vo-vdpau-fps"; impl GetProperty + SetProperty);

plain_property!(VoVdpauCompositeDetect: bool = c"vo-vdpau-composite-detect"; impl GetProperty + SetProperty);

plain_property!(VoVdpauQueuetimeWindowed: i64 = c"vo-vdpau-queuetime-windowed"; impl GetProperty + SetProperty);

plain_property!(VoVdpauQueuetimeFs: i64 = c"vo-vdpau-queuetime-fs"; impl GetProperty + SetProperty);

plain_property!(VoVdpauOutputSurfaces: i64 = c"vo-vdpau-output-surfaces"; impl GetProperty + SetProperty);

plain_property!(VoVdpauColorkey: Color = c"vo-vdpau-colorkey"; impl GetProperty + SetProperty);

plain_property!(VoVdpauForceYuv: bool = c"vo-vdpau-force-yuv"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoVaapiScaling {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "hq")]
    Hq,
    #[serde(rename = "nla")]
    Nla,
}
plain_property!(VoVaapiScaling: Self = c"vo-vaapi-scaling"; impl GetProperty + SetProperty);

plain_property!(VoVaapiScaledOsd: bool = c"vo-vaapi-scaled-osd"; impl GetProperty + SetProperty);

plain_property!(VoNullFps: f64 = c"vo-null-fps"; impl GetProperty + SetProperty);

plain_property!(VoImageOutdir: CString = c"vo-image-outdir"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoImageFormat {
    #[serde(rename = "jpg")]
    Jpg,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jxl")]
    Jxl,
    #[serde(rename = "avif")]
    Avif,
}
plain_property!(VoImageFormat: Self = c"vo-image-format"; impl GetProperty + SetProperty);

plain_property!(VoImageJpegQuality: i64 = c"vo-image-jpeg-quality"; impl GetProperty + SetProperty);

plain_property!(VoImageJpegSourceChroma: bool = c"vo-image-jpeg-source-chroma"; impl GetProperty + SetProperty);

plain_property!(VoImagePngCompression: i64 = c"vo-image-png-compression"; impl GetProperty + SetProperty);

plain_property!(VoImagePngFilter: i64 = c"vo-image-png-filter"; impl GetProperty + SetProperty);

plain_property!(VoImageWebpLossless: bool = c"vo-image-webp-lossless"; impl GetProperty + SetProperty);

plain_property!(VoImageWebpQuality: i64 = c"vo-image-webp-quality"; impl GetProperty + SetProperty);

plain_property!(VoImageWebpCompression: i64 = c"vo-image-webp-compression"; impl GetProperty + SetProperty);

plain_property!(VoImageJxlDistance: f64 = c"vo-image-jxl-distance"; impl GetProperty + SetProperty);

plain_property!(VoImageJxlEffort: i64 = c"vo-image-jxl-effort"; impl GetProperty + SetProperty);

plain_property!(VoImageAvifEncoder: CString = c"vo-image-avif-encoder"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([("usage", String("allintra")), ("crf", String("0")), ("cpu-used", String("8"))]))
// choices: None
// min: None, max: None
// plain_property!(VoImageAvifOpts: () = c"vo-image-avif-opts"; impl GetProperty + SetProperty);

plain_property!(VoImageAvifPixfmt: CString = c"vo-image-avif-pixfmt"; impl GetProperty + SetProperty);

plain_property!(VoImageHighBitDepth: bool = c"vo-image-high-bit-depth"; impl GetProperty + SetProperty);

plain_property!(VoImageTagColorspace: bool = c"vo-image-tag-colorspace"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoTctAlgo {
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "half-blocks")]
    HalfBlocks,
}
plain_property!(VoTctAlgo: Self = c"vo-tct-algo"; impl GetProperty + SetProperty);

plain_property!(VoTctWidth: i64 = c"vo-tct-width"; impl GetProperty + SetProperty);

plain_property!(VoTctHeight: i64 = c"vo-tct-height"; impl GetProperty + SetProperty);

plain_property!(VoTct256: bool = c"vo-tct-256"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoTctBuffering {
    #[serde(rename = "pixel")]
    Pixel,
    #[serde(rename = "line")]
    Line,
    #[serde(rename = "frame")]
    Frame,
}
plain_property!(VoTctBuffering: Self = c"vo-tct-buffering"; impl GetProperty + SetProperty);

plain_property!(VoKittyWidth: i64 = c"vo-kitty-width"; impl GetProperty + SetProperty);

plain_property!(VoKittyHeight: i64 = c"vo-kitty-height"; impl GetProperty + SetProperty);

plain_property!(VoKittyTop: i64 = c"vo-kitty-top"; impl GetProperty + SetProperty);

plain_property!(VoKittyLeft: i64 = c"vo-kitty-left"; impl GetProperty + SetProperty);

plain_property!(VoKittyRows: i64 = c"vo-kitty-rows"; impl GetProperty + SetProperty);

plain_property!(VoKittyCols: i64 = c"vo-kitty-cols"; impl GetProperty + SetProperty);

plain_property!(VoKittyConfigClear: bool = c"vo-kitty-config-clear"; impl GetProperty + SetProperty);

plain_property!(VoKittyAltScreen: bool = c"vo-kitty-alt-screen"; impl GetProperty + SetProperty);

plain_property!(VoKittyUseShm: bool = c"vo-kitty-use-shm"; impl GetProperty + SetProperty);

plain_property!(VoKittyAutoMultiplexerPassthrough: bool = c"vo-kitty-auto-multiplexer-passthrough"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cache {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(Cache: Self = c"cache"; impl GetProperty + SetProperty);

plain_property!(CacheOnDisk: bool = c"cache-on-disk"; impl GetProperty + SetProperty);

plain_property!(DemuxerReadaheadSecs: f64 = c"demuxer-readahead-secs"; impl GetProperty + SetProperty);

plain_property!(DemuxerHysteresisSecs: f64 = c"demuxer-hysteresis-secs"; impl GetProperty + SetProperty);

plain_property!(DemuxerHysteresisBytes: i64 = c"demuxer-hysteresis-bytes"; impl GetProperty + SetProperty);

plain_property!(DemuxerMaxBytes: i64 = c"demuxer-max-bytes"; impl GetProperty + SetProperty);

plain_property!(DemuxerMaxBackBytes: i64 = c"demuxer-max-back-bytes"; impl GetProperty + SetProperty);

plain_property!(DemuxerDonateBuffer: bool = c"demuxer-donate-buffer"; impl GetProperty + SetProperty);

plain_property!(ForceSeekable: bool = c"force-seekable"; impl GetProperty + SetProperty);

plain_property!(CacheSecs: f64 = c"cache-secs"; impl GetProperty + SetProperty);

plain_property!(AccessReferences: bool = c"access-references"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerSeekableCache {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(DemuxerSeekableCache: Self = c"demuxer-seekable-cache"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Index {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "recreate")]
    Recreate,
}
plain_property!(Index: Self = c"index"; impl GetProperty + SetProperty);

plain_property!(MfFps: f64 = c"mf-fps"; impl GetProperty + SetProperty);

plain_property!(MfType: CString = c"mf-type"; impl GetProperty + SetProperty);

plain_property!(SubCreateCcTrack: bool = c"sub-create-cc-track"; impl GetProperty + SetProperty);

plain_property!(StreamRecord: CString = c"stream-record"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoBackwardOverlap {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Keyframes(i64),
}
plain_property!(VideoBackwardOverlap: Self = c"video-backward-overlap"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioBackwardOverlap {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Keyframes(i64),
}
plain_property!(AudioBackwardOverlap: Self = c"audio-backward-overlap"; impl GetProperty + SetProperty);

plain_property!(VideoBackwardBatch: i64 = c"video-backward-batch"; impl GetProperty + SetProperty);

plain_property!(AudioBackwardBatch: i64 = c"audio-backward-batch"; impl GetProperty + SetProperty);

plain_property!(DemuxerBackwardPlaybackStep: f64 = c"demuxer-backward-playback-step"; impl GetProperty + SetProperty);

plain_property!(MetadataCodepage: CString = c"metadata-codepage"; impl GetProperty + SetProperty);

plain_property!(DirectoryFilterTypes: Vec<CString> = c"directory-filter-types"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutocreatePlaylist {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "filter")]
    Filter,
    #[serde(rename = "same")]
    Same,
}
plain_property!(AutocreatePlaylist: Self = c"autocreate-playlist"; impl GetProperty + SetProperty);

plain_property!(RarListAllVolumes: bool = c"rar-list-all-volumes"; impl GetProperty + SetProperty);

plain_property!(DemuxerCacheDir: CString = c"demuxer-cache-dir"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerCacheUnlinkFiles {
    #[serde(rename = "immediate")]
    Immediate,
    #[serde(rename = "whendone")]
    Whendone,
    #[serde(rename = "no")]
    No,
}
plain_property!(DemuxerCacheUnlinkFiles: Self = c"demuxer-cache-unlink-files"; impl GetProperty + SetProperty);

plain_property!(StreamBufferSize: i64 = c"stream-buffer-size"; impl GetProperty + SetProperty);

plain_property!(LoadUnsafePlaylists: bool = c"load-unsafe-playlists"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([]))
// choices: Some(["auto", "waylandvk", "x11vk", "wayland", "x11egl", "drm", "displayvk"])
// min: None, max: None
// plain_property!(GpuContext: () = c"gpu-context"; impl GetProperty + SetProperty);

// FIXME
// type: Object settings list
// default_value: Some(Array([]))
// choices: Some(["auto", "vulkan", "opengl", "vulkan"])
// min: None, max: None
// plain_property!(GpuApi: () = c"gpu-api"; impl GetProperty + SetProperty);

plain_property!(GpuDebug: bool = c"gpu-debug"; impl GetProperty + SetProperty);

plain_property!(GpuSw: bool = c"gpu-sw"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuDumbMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}
plain_property!(GpuDumbMode: Self = c"gpu-dumb-mode"; impl GetProperty + SetProperty);

plain_property!(GammaFactor: f32 = c"gamma-factor"; impl GetProperty + SetProperty);

plain_property!(GammaAuto: bool = c"gamma-auto"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPrim {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "bt.601-525")]
    Bt601525,
    #[serde(rename = "bt.601-625")]
    Bt601625,
    #[serde(rename = "bt.709")]
    Bt709,
    #[serde(rename = "bt.2020")]
    Bt2020,
    #[serde(rename = "bt.470m")]
    Bt470M,
    #[serde(rename = "apple")]
    Apple,
    #[serde(rename = "adobe")]
    Adobe,
    #[serde(rename = "prophoto")]
    Prophoto,
    #[serde(rename = "cie1931")]
    Cie1931,
    #[serde(rename = "dci-p3")]
    DciP3,
    #[serde(rename = "display-p3")]
    DisplayP3,
    #[serde(rename = "v-gamut")]
    VGamut,
    #[serde(rename = "s-gamut")]
    SGamut,
    #[serde(rename = "ebu3213")]
    Ebu3213,
    #[serde(rename = "film-c")]
    FilmC,
    #[serde(rename = "aces-ap0")]
    AcesAp0,
    #[serde(rename = "aces-ap1")]
    AcesAp1,
}
plain_property!(TargetPrim: Self = c"target-prim"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetTrc {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "bt.1886")]
    Bt1886,
    #[serde(rename = "srgb")]
    Srgb,
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "gamma1.8")]
    Gamma1_8,
    #[serde(rename = "gamma2.0")]
    Gamma2_0,
    #[serde(rename = "gamma2.2")]
    Gamma2_2,
    #[serde(rename = "gamma2.4")]
    Gamma2_4,
    #[serde(rename = "gamma2.6")]
    Gamma2_6,
    #[serde(rename = "gamma2.8")]
    Gamma2_8,
    #[serde(rename = "prophoto")]
    Prophoto,
    #[serde(rename = "pq")]
    Pq,
    #[serde(rename = "hlg")]
    Hlg,
    #[serde(rename = "v-log")]
    VLog,
    #[serde(rename = "s-log1")]
    SLog1,
    #[serde(rename = "s-log2")]
    SLog2,
    #[serde(rename = "st428")]
    St428,
    #[serde(rename = "scrgb")]
    Scrgb,
}
plain_property!(TargetTrc: Self = c"target-trc"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPeak {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Nits(i64),
}
plain_property!(TargetPeak: Self = c"target-peak"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HdrReferenceWhite {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Nits(i64),
}
plain_property!(HdrReferenceWhite: Self = c"hdr-reference-white"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SdrAdjustGamma {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}
plain_property!(SdrAdjustGamma: Self = c"sdr-adjust-gamma"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatSrgbAsPower22 {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "both")]
    Both,
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(TreatSrgbAsPower22: Self = c"treat-srgb-as-power22"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetContrast {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Ratio(i64),
}
plain_property!(TargetContrast: Self = c"target-contrast"; impl GetProperty + SetProperty);

plain_property!(TargetGamut: CString = c"target-gamut"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToneMapping {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "clip")]
    Clip,
    #[serde(rename = "mobius")]
    Mobius,
    #[serde(rename = "reinhard")]
    Reinhard,
    #[serde(rename = "hable")]
    Hable,
    #[serde(rename = "gamma")]
    Gamma,
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "spline")]
    Spline,
    #[serde(rename = "bt.2390")]
    Bt2390,
    #[serde(rename = "bt.2446a")]
    Bt2446A,
    #[serde(rename = "st2094-40")]
    St209440,
    #[serde(rename = "st2094-10")]
    St209410,
}
plain_property!(ToneMapping: Self = c"tone-mapping"; impl GetProperty + SetProperty);

plain_property!(ToneMappingParam: DefaultOr<f32> = c"tone-mapping-param"; impl GetProperty + SetProperty);

plain_property!(InverseToneMapping: bool = c"inverse-tone-mapping"; impl GetProperty + SetProperty);

plain_property!(ToneMappingMaxBoost: f32 = c"tone-mapping-max-boost"; impl GetProperty + SetProperty);

plain_property!(ToneMappingVisualize: bool = c"tone-mapping-visualize"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamutMappingMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "clip")]
    Clip,
    #[serde(rename = "perceptual")]
    Perceptual,
    #[serde(rename = "relative")]
    Relative,
    #[serde(rename = "saturation")]
    Saturation,
    #[serde(rename = "absolute")]
    Absolute,
    #[serde(rename = "desaturate")]
    Desaturate,
    #[serde(rename = "darken")]
    Darken,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "linear")]
    Linear,
}
plain_property!(GamutMappingMode: Self = c"gamut-mapping-mode"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HdrComputePeak {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}
plain_property!(HdrComputePeak: Self = c"hdr-compute-peak"; impl GetProperty + SetProperty);

plain_property!(HdrPeakPercentile: f32 = c"hdr-peak-percentile"; impl GetProperty + SetProperty);

plain_property!(HdrPeakDecayRate: f32 = c"hdr-peak-decay-rate"; impl GetProperty + SetProperty);

plain_property!(HdrSceneThresholdLow: f32 = c"hdr-scene-threshold-low"; impl GetProperty + SetProperty);

plain_property!(HdrSceneThresholdHigh: f32 = c"hdr-scene-threshold-high"; impl GetProperty + SetProperty);

plain_property!(HdrContrastRecovery: f32 = c"hdr-contrast-recovery"; impl GetProperty + SetProperty);

plain_property!(HdrContrastSmoothness: f32 = c"hdr-contrast-smoothness"; impl GetProperty + SetProperty);

plain_property!(HdrMasteringClip: f32 = c"hdr-mastering-clip"; impl GetProperty + SetProperty);

plain_property!(HdrFilmStrength: f32 = c"hdr-film-strength"; impl GetProperty + SetProperty);

plain_property!(OpenglPbo: bool = c"opengl-pbo"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scale {
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic_fast")]
    BicubicFast,
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "jinc")]
    Jinc,
    #[serde(rename = "ewa_lanczos")]
    EwaLanczos,
    #[serde(rename = "ewa_hanning")]
    EwaHanning,
    #[serde(rename = "ewa_ginseng")]
    EwaGinseng,
    #[serde(rename = "ewa_lanczossharp")]
    EwaLanczossharp,
    #[serde(rename = "ewa_lanczos4sharpest")]
    EwaLanczos4Sharpest,
    #[serde(rename = "ewa_lanczossoft")]
    EwaLanczossoft,
    #[serde(rename = "haasnsoft")]
    Haasnsoft,
    #[serde(rename = "ewa_robidoux")]
    EwaRobidoux,
    #[serde(rename = "ewa_robidouxsharp")]
    EwaRobidouxsharp,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
}
plain_property!(Scale: Self = c"scale"; impl GetProperty + SetProperty);

plain_property!(ScaleParam1: DefaultOr<f32> = c"scale-param1"; impl GetProperty + SetProperty);

plain_property!(ScaleParam2: DefaultOr<f32> = c"scale-param2"; impl GetProperty + SetProperty);

plain_property!(ScaleBlur: f32 = c"scale-blur"; impl GetProperty + SetProperty);

plain_property!(ScaleTaper: f32 = c"scale-taper"; impl GetProperty + SetProperty);

plain_property!(ScaleWparam: DefaultOr<f32> = c"scale-wparam"; impl GetProperty + SetProperty);

plain_property!(ScaleWtaper: f32 = c"scale-wtaper"; impl GetProperty + SetProperty);

plain_property!(ScaleClamp: f32 = c"scale-clamp"; impl GetProperty + SetProperty);

plain_property!(ScaleRadius: f32 = c"scale-radius"; impl GetProperty + SetProperty);

plain_property!(ScaleAntiring: f32 = c"scale-antiring"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}
plain_property!(ScaleWindow: Self = c"scale-window"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dscale {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic_fast")]
    BicubicFast,
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "jinc")]
    Jinc,
    #[serde(rename = "ewa_lanczos")]
    EwaLanczos,
    #[serde(rename = "ewa_hanning")]
    EwaHanning,
    #[serde(rename = "ewa_ginseng")]
    EwaGinseng,
    #[serde(rename = "ewa_lanczossharp")]
    EwaLanczossharp,
    #[serde(rename = "ewa_lanczos4sharpest")]
    EwaLanczos4Sharpest,
    #[serde(rename = "ewa_lanczossoft")]
    EwaLanczossoft,
    #[serde(rename = "haasnsoft")]
    Haasnsoft,
    #[serde(rename = "ewa_robidoux")]
    EwaRobidoux,
    #[serde(rename = "ewa_robidouxsharp")]
    EwaRobidouxsharp,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
}
plain_property!(Dscale: Self = c"dscale"; impl GetProperty + SetProperty);

plain_property!(DscaleParam1: DefaultOr<f32> = c"dscale-param1"; impl GetProperty + SetProperty);

plain_property!(DscaleParam2: DefaultOr<f32> = c"dscale-param2"; impl GetProperty + SetProperty);

plain_property!(DscaleBlur: f32 = c"dscale-blur"; impl GetProperty + SetProperty);

plain_property!(DscaleTaper: f32 = c"dscale-taper"; impl GetProperty + SetProperty);

plain_property!(DscaleWparam: DefaultOr<f32> = c"dscale-wparam"; impl GetProperty + SetProperty);

plain_property!(DscaleWtaper: f32 = c"dscale-wtaper"; impl GetProperty + SetProperty);

plain_property!(DscaleClamp: f32 = c"dscale-clamp"; impl GetProperty + SetProperty);

plain_property!(DscaleRadius: f32 = c"dscale-radius"; impl GetProperty + SetProperty);

plain_property!(DscaleAntiring: f32 = c"dscale-antiring"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DscaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}
plain_property!(DscaleWindow: Self = c"dscale-window"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cscale {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic_fast")]
    BicubicFast,
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "jinc")]
    Jinc,
    #[serde(rename = "ewa_lanczos")]
    EwaLanczos,
    #[serde(rename = "ewa_hanning")]
    EwaHanning,
    #[serde(rename = "ewa_ginseng")]
    EwaGinseng,
    #[serde(rename = "ewa_lanczossharp")]
    EwaLanczossharp,
    #[serde(rename = "ewa_lanczos4sharpest")]
    EwaLanczos4Sharpest,
    #[serde(rename = "ewa_lanczossoft")]
    EwaLanczossoft,
    #[serde(rename = "haasnsoft")]
    Haasnsoft,
    #[serde(rename = "ewa_robidoux")]
    EwaRobidoux,
    #[serde(rename = "ewa_robidouxsharp")]
    EwaRobidouxsharp,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
}
plain_property!(Cscale: Self = c"cscale"; impl GetProperty + SetProperty);

plain_property!(CscaleParam1: DefaultOr<f32> = c"cscale-param1"; impl GetProperty + SetProperty);

plain_property!(CscaleParam2: DefaultOr<f32> = c"cscale-param2"; impl GetProperty + SetProperty);

plain_property!(CscaleBlur: f32 = c"cscale-blur"; impl GetProperty + SetProperty);

plain_property!(CscaleTaper: f32 = c"cscale-taper"; impl GetProperty + SetProperty);

plain_property!(CscaleWparam: DefaultOr<f32> = c"cscale-wparam"; impl GetProperty + SetProperty);

plain_property!(CscaleWtaper: f32 = c"cscale-wtaper"; impl GetProperty + SetProperty);

plain_property!(CscaleClamp: f32 = c"cscale-clamp"; impl GetProperty + SetProperty);

plain_property!(CscaleRadius: f32 = c"cscale-radius"; impl GetProperty + SetProperty);

plain_property!(CscaleAntiring: f32 = c"cscale-antiring"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CscaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}
plain_property!(CscaleWindow: Self = c"cscale-window"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tscale {
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}
plain_property!(Tscale: Self = c"tscale"; impl GetProperty + SetProperty);

plain_property!(TscaleParam1: DefaultOr<f32> = c"tscale-param1"; impl GetProperty + SetProperty);

plain_property!(TscaleParam2: DefaultOr<f32> = c"tscale-param2"; impl GetProperty + SetProperty);

plain_property!(TscaleBlur: f32 = c"tscale-blur"; impl GetProperty + SetProperty);

plain_property!(TscaleTaper: f32 = c"tscale-taper"; impl GetProperty + SetProperty);

plain_property!(TscaleWparam: DefaultOr<f32> = c"tscale-wparam"; impl GetProperty + SetProperty);

plain_property!(TscaleWtaper: f32 = c"tscale-wtaper"; impl GetProperty + SetProperty);

plain_property!(TscaleClamp: f32 = c"tscale-clamp"; impl GetProperty + SetProperty);

plain_property!(TscaleRadius: f32 = c"tscale-radius"; impl GetProperty + SetProperty);

plain_property!(TscaleAntiring: f32 = c"tscale-antiring"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TscaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}
plain_property!(TscaleWindow: Self = c"tscale-window"; impl GetProperty + SetProperty);

plain_property!(ScalerResizesOnly: bool = c"scaler-resizes-only"; impl GetProperty + SetProperty);

plain_property!(CorrectDownscaling: bool = c"correct-downscaling"; impl GetProperty + SetProperty);

plain_property!(LinearDownscaling: bool = c"linear-downscaling"; impl GetProperty + SetProperty);

plain_property!(LinearUpscaling: bool = c"linear-upscaling"; impl GetProperty + SetProperty);

plain_property!(SigmoidUpscaling: bool = c"sigmoid-upscaling"; impl GetProperty + SetProperty);

plain_property!(SigmoidCenter: f32 = c"sigmoid-center"; impl GetProperty + SetProperty);

plain_property!(SigmoidSlope: f32 = c"sigmoid-slope"; impl GetProperty + SetProperty);

plain_property!(FboFormat: CString = c"fbo-format"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DitherDepth {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Bits(i64),
}
plain_property!(DitherDepth: Self = c"dither-depth"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dither {
    #[serde(rename = "fruit")]
    Fruit,
    #[serde(rename = "ordered")]
    Ordered,
    #[serde(rename = "error-diffusion")]
    ErrorDiffusion,
    #[serde(rename = "no")]
    No,
}
plain_property!(Dither: Self = c"dither"; impl GetProperty + SetProperty);

plain_property!(DitherSizeFruit: i64 = c"dither-size-fruit"; impl GetProperty + SetProperty);

plain_property!(TemporalDither: bool = c"temporal-dither"; impl GetProperty + SetProperty);

plain_property!(TemporalDitherPeriod: i64 = c"temporal-dither-period"; impl GetProperty + SetProperty);

plain_property!(ErrorDiffusion: CString = c"error-diffusion"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Background {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "color")]
    Color,
    #[serde(rename = "tiles")]
    Tiles,
}
plain_property!(Background: Self = c"background"; impl GetProperty + SetProperty);

plain_property!(OpenglRectangleTextures: bool = c"opengl-rectangle-textures"; impl GetProperty + SetProperty);

plain_property!(BackgroundColor: Color = c"background-color"; impl GetProperty + SetProperty);

plain_property!(BackgroundTileColor0: Color = c"background-tile-color-0"; impl GetProperty + SetProperty);

plain_property!(BackgroundTileColor1: Color = c"background-tile-color-1"; impl GetProperty + SetProperty);

plain_property!(BackgroundTileSize: i64 = c"background-tile-size"; impl GetProperty + SetProperty);

plain_property!(Interpolation: bool = c"interpolation"; impl GetProperty + SetProperty);

plain_property!(InterpolationThreshold: f32 = c"interpolation-threshold"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendSubtitles {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "video")]
    Video,
}
plain_property!(BlendSubtitles: Self = c"blend-subtitles"; impl GetProperty + SetProperty);

plain_property!(GlslShaders: Vec<CString> = c"glsl-shaders"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(GlslShaderOpts: () = c"glsl-shader-opts"; impl GetProperty + SetProperty);

plain_property!(Deband: bool = c"deband"; impl GetProperty + SetProperty);

plain_property!(Sharpen: f32 = c"sharpen"; impl GetProperty + SetProperty);

plain_property!(GpuTexPadX: i64 = c"gpu-tex-pad-x"; impl GetProperty + SetProperty);

plain_property!(GpuTexPadY: i64 = c"gpu-tex-pad-y"; impl GetProperty + SetProperty);

plain_property!(GpuShaderCache: bool = c"gpu-shader-cache"; impl GetProperty + SetProperty);

plain_property!(GpuShaderCacheDir: CString = c"gpu-shader-cache-dir"; impl GetProperty + SetProperty);

plain_property!(GpuHwdecInterop: CString = c"gpu-hwdec-interop"; impl GetProperty + SetProperty);

plain_property!(DebandIterations: i64 = c"deband-iterations"; impl GetProperty + SetProperty);

plain_property!(DebandThreshold: f32 = c"deband-threshold"; impl GetProperty + SetProperty);

plain_property!(DebandRange: f32 = c"deband-range"; impl GetProperty + SetProperty);

plain_property!(DebandGrain: f32 = c"deband-grain"; impl GetProperty + SetProperty);

plain_property!(UseEmbeddedIccProfile: bool = c"use-embedded-icc-profile"; impl GetProperty + SetProperty);

plain_property!(IccProfile: CString = c"icc-profile"; impl GetProperty + SetProperty);

plain_property!(IccProfileAuto: bool = c"icc-profile-auto"; impl GetProperty + SetProperty);

plain_property!(IccCache: bool = c"icc-cache"; impl GetProperty + SetProperty);

plain_property!(IccCacheDir: CString = c"icc-cache-dir"; impl GetProperty + SetProperty);

plain_property!(IccIntent: i64 = c"icc-intent"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IccForceContrast {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Ratio(i64),
}
plain_property!(IccForceContrast: Self = c"icc-force-contrast"; impl GetProperty + SetProperty);

plain_property!(Icc3DlutSize: CString = c"icc-3dlut-size"; impl GetProperty + SetProperty);

plain_property!(IccUseLuma: bool = c"icc-use-luma"; impl GetProperty + SetProperty);

plain_property!(ToneMappingKneeAdaptation: f32 = c"tone-mapping-knee-adaptation"; impl GetProperty + SetProperty);

plain_property!(ToneMappingKneeMinimum: f32 = c"tone-mapping-knee-minimum"; impl GetProperty + SetProperty);

plain_property!(ToneMappingKneeMaximum: f32 = c"tone-mapping-knee-maximum"; impl GetProperty + SetProperty);

plain_property!(ToneMappingKneeDefault: f32 = c"tone-mapping-knee-default"; impl GetProperty + SetProperty);

plain_property!(ToneMappingKneeOffset: f32 = c"tone-mapping-knee-offset"; impl GetProperty + SetProperty);

plain_property!(ToneMappingSlopeTuning: f32 = c"tone-mapping-slope-tuning"; impl GetProperty + SetProperty);

plain_property!(ToneMappingSlopeOffset: f32 = c"tone-mapping-slope-offset"; impl GetProperty + SetProperty);

plain_property!(ToneMappingSplineContrast: f32 = c"tone-mapping-spline-contrast"; impl GetProperty + SetProperty);

plain_property!(ToneMappingReinhardContrast: f32 = c"tone-mapping-reinhard-contrast"; impl GetProperty + SetProperty);

plain_property!(ToneMappingLinearKnee: f32 = c"tone-mapping-linear-knee"; impl GetProperty + SetProperty);

plain_property!(ToneMappingExposure: f32 = c"tone-mapping-exposure"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubHdrPeak {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "sdr")]
    Sdr,
    #[serde(untagged)]
    Nits(i64),
}
plain_property!(SubHdrPeak: Self = c"sub-hdr-peak"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageSubsHdrPeak {
    #[serde(rename = "sdr")]
    Sdr,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "video-static")]
    VideoStatic,
    #[serde(rename = "video-dynamic")]
    VideoDynamic,
    #[serde(untagged)]
    Nits(i64),
}
plain_property!(ImageSubsHdrPeak: Self = c"image-subs-hdr-peak"; impl GetProperty + SetProperty);

plain_property!(AllowDelayedPeakDetect: bool = c"allow-delayed-peak-detect"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BorderBackground {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "color")]
    Color,
    #[serde(rename = "tiles")]
    Tiles,
    #[serde(rename = "blur")]
    Blur,
}
plain_property!(BorderBackground: Self = c"border-background"; impl GetProperty + SetProperty);

plain_property!(BackgroundBlurRadius: f32 = c"background-blur-radius"; impl GetProperty + SetProperty);

plain_property!(CornerRounding: f32 = c"corner-rounding"; impl GetProperty + SetProperty);

plain_property!(InterpolationPreserve: bool = c"interpolation-preserve"; impl GetProperty + SetProperty);

plain_property!(Lut: CString = c"lut"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LutType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "native")]
    Native,
    #[serde(rename = "normalized")]
    Normalized,
    #[serde(rename = "conversion")]
    Conversion,
}
plain_property!(LutType: Self = c"lut-type"; impl GetProperty + SetProperty);

plain_property!(ImageLut: CString = c"image-lut"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageLutType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "native")]
    Native,
    #[serde(rename = "normalized")]
    Normalized,
    #[serde(rename = "conversion")]
    Conversion,
}
plain_property!(ImageLutType: Self = c"image-lut-type"; impl GetProperty + SetProperty);

plain_property!(TargetLut: CString = c"target-lut"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetColorspaceHint {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}
plain_property!(TargetColorspaceHint: Self = c"target-colorspace-hint"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetColorspaceHintMode {
    #[serde(rename = "target")]
    Target,
    #[serde(rename = "source")]
    Source,
    #[serde(rename = "source-dynamic")]
    SourceDynamic,
}
plain_property!(TargetColorspaceHintMode: Self = c"target-colorspace-hint-mode"; impl GetProperty + SetProperty);

plain_property!(TargetColorspaceHintStrict: bool = c"target-colorspace-hint-strict"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(LibplaceboOpts: () = c"libplacebo-opts"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpirvCompiler {
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(SpirvCompiler: Self = c"spirv-compiler"; impl GetProperty + SetProperty);

plain_property!(OpenglGlfinish: bool = c"opengl-glfinish"; impl GetProperty + SetProperty);

plain_property!(OpenglWaitvsync: bool = c"opengl-waitvsync"; impl GetProperty + SetProperty);

plain_property!(OpenglSwapinterval: i64 = c"opengl-swapinterval"; impl GetProperty + SetProperty);

plain_property!(OpenglCheckPatternA: i64 = c"opengl-check-pattern-a"; impl GetProperty + SetProperty);

plain_property!(OpenglCheckPatternB: i64 = c"opengl-check-pattern-b"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenglEs {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}
plain_property!(OpenglEs: Self = c"opengl-es"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenglEarlyFlush {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(OpenglEarlyFlush: Self = c"opengl-early-flush"; impl GetProperty + SetProperty);

plain_property!(EglConfigId: i64 = c"egl-config-id"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EglOutputFormat {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "rgb8")]
    Rgb8,
    #[serde(rename = "rgba8")]
    Rgba8,
    #[serde(rename = "rgb10")]
    Rgb10,
    #[serde(rename = "rgb10_a2")]
    Rgb10A2,
    #[serde(rename = "rgb16")]
    Rgb16,
    #[serde(rename = "rgba16")]
    Rgba16,
    #[serde(rename = "rgb16f")]
    Rgb16F,
    #[serde(rename = "rgba16f")]
    Rgba16F,
    #[serde(rename = "rgb32f")]
    Rgb32F,
    #[serde(rename = "rgba32f")]
    Rgba32F,
}
plain_property!(EglOutputFormat: Self = c"egl-output-format"; impl GetProperty + SetProperty);

plain_property!(VulkanDevice: CString = c"vulkan-device"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VulkanSwapMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "fifo")]
    Fifo,
    #[serde(rename = "fifo-relaxed")]
    FifoRelaxed,
    #[serde(rename = "mailbox")]
    Mailbox,
    #[serde(rename = "immediate")]
    Immediate,
}
plain_property!(VulkanSwapMode: Self = c"vulkan-swap-mode"; impl GetProperty + SetProperty);

plain_property!(VulkanQueueCount: i64 = c"vulkan-queue-count"; impl GetProperty + SetProperty);

plain_property!(VulkanAsyncTransfer: bool = c"vulkan-async-transfer"; impl GetProperty + SetProperty);

plain_property!(VulkanAsyncCompute: bool = c"vulkan-async-compute"; impl GetProperty + SetProperty);

plain_property!(VulkanDisplayDisplay: i64 = c"vulkan-display-display"; impl GetProperty + SetProperty);

plain_property!(VulkanDisplayMode: i64 = c"vulkan-display-mode"; impl GetProperty + SetProperty);

plain_property!(VulkanDisplayPlane: i64 = c"vulkan-display-plane"; impl GetProperty + SetProperty);

plain_property!(DrmDevice: CString = c"drm-device"; impl GetProperty + SetProperty);

plain_property!(DrmConnector: CString = c"drm-connector"; impl GetProperty + SetProperty);

plain_property!(DrmMode: CString = c"drm-mode"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmDrawPlane {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "overlay")]
    Overlay,
    #[serde(untagged)]
    Index(i64),
}
plain_property!(DrmDrawPlane: Self = c"drm-draw-plane"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmDrmprimeVideoPlane {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "overlay")]
    Overlay,
    #[serde(untagged)]
    Index(i64),
}
plain_property!(DrmDrmprimeVideoPlane: Self = c"drm-drmprime-video-plane"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmFormat {
    #[serde(rename = "xrgb8888")]
    Xrgb8888,
    #[serde(rename = "xrgb2101010")]
    Xrgb2101010,
    #[serde(rename = "xbgr8888")]
    Xbgr8888,
    #[serde(rename = "xbgr2101010")]
    Xbgr2101010,
    #[serde(rename = "rgb565")]
    Rgb565,
    #[serde(rename = "yuyv")]
    Yuyv,
}
plain_property!(DrmFormat: Self = c"drm-format"; impl GetProperty + SetProperty);

// FIXME
// type: Window size
// default_value: Some(String(""))
// choices: None
// min: None, max: None
// plain_property!(DrmDrawSurfaceSize: () = c"drm-draw-surface-size"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmVrrEnabled {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}
plain_property!(DrmVrrEnabled: Self = c"drm-vrr-enabled"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CudaDecodeDevice {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Device(i64),
}
plain_property!(CudaDecodeDevice: Self = c"cuda-decode-device"; impl GetProperty + SetProperty);

plain_property!(VaapiDevice: CString = c"vaapi-device"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwsScaler {
    #[serde(rename = "fast-bilinear")]
    FastBilinear,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "x")]
    X,
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "area")]
    Area,
    #[serde(rename = "bicublin")]
    Bicublin,
    #[serde(rename = "gauss")]
    Gauss,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "spline")]
    Spline,
}
plain_property!(SwsScaler: Self = c"sws-scaler"; impl GetProperty + SetProperty);

plain_property!(SwsLgb: f32 = c"sws-lgb"; impl GetProperty + SetProperty);

plain_property!(SwsCgb: f32 = c"sws-cgb"; impl GetProperty + SetProperty);

plain_property!(SwsCvs: i64 = c"sws-cvs"; impl GetProperty + SetProperty);

plain_property!(SwsChs: i64 = c"sws-chs"; impl GetProperty + SetProperty);

plain_property!(SwsLs: f32 = c"sws-ls"; impl GetProperty + SetProperty);

plain_property!(SwsCs: f32 = c"sws-cs"; impl GetProperty + SetProperty);

plain_property!(SwsFast: bool = c"sws-fast"; impl GetProperty + SetProperty);

plain_property!(SwsBitexact: bool = c"sws-bitexact"; impl GetProperty + SetProperty);

plain_property!(SwsAllowZimg: bool = c"sws-allow-zimg"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgScaler {
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "lanczos")]
    Lanczos,
}
plain_property!(ZimgScaler: Self = c"zimg-scaler"; impl GetProperty + SetProperty);

plain_property!(ZimgScalerParamA: DefaultOr<f64> = c"zimg-scaler-param-a"; impl GetProperty + SetProperty);

plain_property!(ZimgScalerParamB: DefaultOr<f64> = c"zimg-scaler-param-b"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgScalerChroma {
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "lanczos")]
    Lanczos,
}
plain_property!(ZimgScalerChroma: Self = c"zimg-scaler-chroma"; impl GetProperty + SetProperty);

plain_property!(ZimgScalerChromaParamA: DefaultOr<f64> = c"zimg-scaler-chroma-param-a"; impl GetProperty + SetProperty);

plain_property!(ZimgScalerChromaParamB: DefaultOr<f64> = c"zimg-scaler-chroma-param-b"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgDither {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "ordered")]
    Ordered,
    #[serde(rename = "random")]
    Random,
    #[serde(rename = "error-diffusion")]
    ErrorDiffusion,
}
plain_property!(ZimgDither: Self = c"zimg-dither"; impl GetProperty + SetProperty);

plain_property!(ZimgFast: bool = c"zimg-fast"; impl GetProperty + SetProperty);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgThreads {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Threads(i64),
}
plain_property!(ZimgThreads: Self = c"zimg-threads"; impl GetProperty + SetProperty);

plain_property!(O: CString = c"o"; impl GetProperty + SetProperty);

plain_property!(Of: CString = c"of"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(Ofopts: () = c"ofopts"; impl GetProperty + SetProperty);

plain_property!(Ovc: CString = c"ovc"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(Ovcopts: () = c"ovcopts"; impl GetProperty + SetProperty);

plain_property!(Oac: CString = c"oac"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(Oacopts: () = c"oacopts"; impl GetProperty + SetProperty);

plain_property!(Orawts: bool = c"orawts"; impl GetProperty + SetProperty);

plain_property!(OcopyMetadata: bool = c"ocopy-metadata"; impl GetProperty + SetProperty);

// FIXME
// type: Key/value list
// default_value: Some(Map([]))
// choices: None
// min: None, max: None
// plain_property!(OsetMetadata: () = c"oset-metadata"; impl GetProperty + SetProperty);

plain_property!(OremoveMetadata: Vec<CString> = c"oremove-metadata"; impl GetProperty + SetProperty);

plain_property!(Pid: i64 = c"pid"; impl GetProperty);

plain_property!(AudioSpeedCorrection: f64 = c"audio-speed-correction"; impl GetProperty);

plain_property!(VideoSpeedCorrection: f64 = c"video-speed-correction"; impl GetProperty);

plain_property!(DisplaySyncActive: bool = c"display-sync-active"; impl GetProperty);

plain_property!(Filename: CString = c"filename"; impl GetProperty);

plain_property!(Env: CString = c"env"; impl GetProperty);

plain_property!(StreamOpenFilename: CString = c"stream-open-filename"; impl GetProperty);

plain_property!(FileSize: i64 = c"file-size"; impl GetProperty);

plain_property!(Path: CString = c"path"; impl GetProperty);

plain_property!(MediaTitle: CString = c"media-title"; impl GetProperty);

plain_property!(StreamPath: CString = c"stream-path"; impl GetProperty);

plain_property!(CurrentDemuxer: CString = c"current-demuxer"; impl GetProperty);

plain_property!(FileFormat: CString = c"file-format"; impl GetProperty);

plain_property!(StreamPos: i64 = c"stream-pos"; impl GetProperty);

// FIXME
// plain_property!(StreamEnd: () = c"stream-end"; impl GetProperty);

plain_property!(Duration: f64 = c"duration"; impl GetProperty);

plain_property!(Avsync: f64 = c"avsync"; impl GetProperty);

plain_property!(TotalAvsyncChange: f64 = c"total-avsync-change"; impl GetProperty);

plain_property!(MistimedFrameCount: i64 = c"mistimed-frame-count"; impl GetProperty);

plain_property!(VsyncRatio: f64 = c"vsync-ratio"; impl GetProperty);

plain_property!(DisplayWidth: i64 = c"display-width"; impl GetProperty);

plain_property!(DisplayHeight: i64 = c"display-height"; impl GetProperty);

plain_property!(DecoderFrameDropCount: i64 = c"decoder-frame-drop-count"; impl GetProperty);

plain_property!(FrameDropCount: i64 = c"frame-drop-count"; impl GetProperty);

plain_property!(VoDelayedFrameCount: i64 = c"vo-delayed-frame-count"; impl GetProperty);

plain_property!(VoPresentationDelay: f64 = c"vo-presentation-delay"; impl GetProperty);

// FIXME
// plain_property!(PercentPos: () = c"percent-pos"; impl GetProperty);

plain_property!(TimePos: f64 = c"time-pos"; impl GetProperty);

plain_property!(TimeRemaining: f64 = c"time-remaining"; impl GetProperty);

plain_property!(AudioPts: f64 = c"audio-pts"; impl GetProperty);

plain_property!(PlaytimeRemaining: f64 = c"playtime-remaining"; impl GetProperty);

plain_property!(RemainingFileLoops: i64 = c"remaining-file-loops"; impl GetProperty);

plain_property!(RemainingAbLoops: i64 = c"remaining-ab-loops"; impl GetProperty);

// FIXME
// plain_property!(Chapter: () = c"chapter"; impl GetProperty);

plain_property!(CurrentEdition: i64 = c"current-edition"; impl GetProperty);

plain_property!(DiscMenuActive: bool = c"disc-menu-active"; impl GetProperty);

plain_property!(Chapters: i64 = c"chapters"; impl GetProperty);

plain_property!(Editions: i64 = c"editions"; impl GetProperty);

// FIXME
// plain_property!(Metadata: () = c"metadata"; impl GetProperty);

// FIXME
// plain_property!(FilteredMetadata: () = c"filtered-metadata"; impl GetProperty);

// FIXME
// plain_property!(ChapterMetadata: () = c"chapter-metadata"; impl GetProperty);

// FIXME
// plain_property!(VfMetadata: () = c"vf-metadata"; impl GetProperty);

// FIXME
// plain_property!(AfMetadata: () = c"af-metadata"; impl GetProperty);

plain_property!(CoreIdle: bool = c"core-idle"; impl GetProperty);

plain_property!(EofReached: bool = c"eof-reached"; impl GetProperty);

plain_property!(Seeking: bool = c"seeking"; impl GetProperty);

plain_property!(PlaybackAbort: bool = c"playback-abort"; impl GetProperty);

plain_property!(CacheSpeed: i64 = c"cache-speed"; impl GetProperty);

plain_property!(DemuxerCacheDuration: f64 = c"demuxer-cache-duration"; impl GetProperty);

plain_property!(DemuxerCacheTime: f64 = c"demuxer-cache-time"; impl GetProperty);

plain_property!(DemuxerCacheIdle: bool = c"demuxer-cache-idle"; impl GetProperty);

plain_property!(DemuxerStartTime: f64 = c"demuxer-start-time"; impl GetProperty);

// FIXME
// plain_property!(DemuxerCacheState: () = c"demuxer-cache-state"; impl GetProperty);

plain_property!(CacheBufferingState: i64 = c"cache-buffering-state"; impl GetProperty);

plain_property!(PausedForCache: bool = c"paused-for-cache"; impl GetProperty);

plain_property!(DemuxerViaNetwork: bool = c"demuxer-via-network"; impl GetProperty);

plain_property!(Clock: CString = c"clock"; impl GetProperty);

plain_property!(Seekable: bool = c"seekable"; impl GetProperty);

plain_property!(PartiallySeekable: bool = c"partially-seekable"; impl GetProperty);

plain_property!(DeinterlaceActive: bool = c"deinterlace-active"; impl GetProperty);

plain_property!(IdleActive: bool = c"idle-active"; impl GetProperty);

plain_property!(WindowId: i64 = c"window-id"; impl GetProperty);

plain_property!(DisplaySwapchain: i64 = c"display-swapchain"; impl GetProperty);

// FIXME
// plain_property!(ChapterList: () = c"chapter-list"; impl GetProperty);

// FIXME
// plain_property!(TrackList: () = c"track-list"; impl GetProperty);

// FIXME
// plain_property!(CurrentTracks: () = c"current-tracks"; impl GetProperty);

// FIXME
// plain_property!(EditionList: () = c"edition-list"; impl GetProperty);

// FIXME
// plain_property!(Playlist: () = c"playlist"; impl GetProperty);

plain_property!(PlaylistPath: CString = c"playlist-path"; impl GetProperty);

// FIXME
// plain_property!(PlaylistPos: () = c"playlist-pos"; impl GetProperty);

// FIXME
// plain_property!(PlaylistPos1: () = c"playlist-pos-1"; impl GetProperty);

// FIXME
// plain_property!(PlaylistCurrentPos: () = c"playlist-current-pos"; impl GetProperty);

plain_property!(PlaylistPlayingPos: i64 = c"playlist-playing-pos"; impl GetProperty);

plain_property!(MixerActive: bool = c"mixer-active"; impl GetProperty);

// FIXME
// plain_property!(AoVolume: () = c"ao-volume"; impl GetProperty);

// FIXME
// plain_property!(AoMute: () = c"ao-mute"; impl GetProperty);

// FIXME
// plain_property!(AudioParams: () = c"audio-params"; impl GetProperty);

// FIXME
// plain_property!(AudioOutParams: () = c"audio-out-params"; impl GetProperty);

// FIXME
// plain_property!(AudioDeviceList: () = c"audio-device-list"; impl GetProperty);

plain_property!(CurrentAo: CString = c"current-ao"; impl GetProperty);

// FIXME
// plain_property!(VideoTargetParams: () = c"video-target-params"; impl GetProperty);

// FIXME
// plain_property!(VideoOutParams: () = c"video-out-params"; impl GetProperty);

// FIXME
// plain_property!(VideoDecParams: () = c"video-dec-params"; impl GetProperty);

// FIXME
// plain_property!(VideoParams: () = c"video-params"; impl GetProperty);

// FIXME
// plain_property!(VideoFrameInfo: () = c"video-frame-info"; impl GetProperty);

plain_property!(CurrentWindowScale: f64 = c"current-window-scale"; impl GetProperty);

plain_property!(VoConfigured: bool = c"vo-configured"; impl GetProperty);

// FIXME
// plain_property!(VoPasses: () = c"vo-passes"; impl GetProperty);

// FIXME
// plain_property!(PerfInfo: () = c"perf-info"; impl GetProperty);

plain_property!(CurrentVo: CString = c"current-vo"; impl GetProperty);

plain_property!(CurrentGpuContext: CString = c"current-gpu-context"; impl GetProperty);

plain_property!(ContainerFps: f32 = c"container-fps"; impl GetProperty);

plain_property!(EstimatedVfFps: f64 = c"estimated-vf-fps"; impl GetProperty);

plain_property!(HwdecCurrent: CString = c"hwdec-current"; impl GetProperty);

plain_property!(HwdecInterop: CString = c"hwdec-interop"; impl GetProperty);

plain_property!(EstimatedFrameCount: i64 = c"estimated-frame-count"; impl GetProperty);

plain_property!(EstimatedFrameNumber: i64 = c"estimated-frame-number"; impl GetProperty);

// FIXME
// plain_property!(OsdDimensions: () = c"osd-dimensions"; impl GetProperty);

plain_property!(OsdSymCc: CString = c"osd-sym-cc"; impl GetProperty);

// FIXME
// plain_property!(OsdAssCc: () = c"osd-ass-cc"; impl GetProperty);

plain_property!(TermClipCc: CString = c"term-clip-cc"; impl GetProperty);

// FIXME
// plain_property!(MousePos: () = c"mouse-pos"; impl GetProperty);

// FIXME
// plain_property!(TouchPos: () = c"touch-pos"; impl GetProperty);

// FIXME
// plain_property!(TabletPos: () = c"tablet-pos"; impl GetProperty);

// FIXME
// plain_property!(DroppedFiles: () = c"dropped-files"; impl GetProperty);

// FIXME
// plain_property!(SubAssExtradata: () = c"sub-ass-extradata"; impl GetProperty);

// FIXME
// plain_property!(SubText: () = c"sub-text"; impl GetProperty);

// FIXME
// plain_property!(SecondarySubText: () = c"secondary-sub-text"; impl GetProperty);

plain_property!(SubStart: f64 = c"sub-start"; impl GetProperty);

plain_property!(SecondarySubStart: f64 = c"secondary-sub-start"; impl GetProperty);

plain_property!(SubEnd: f64 = c"sub-end"; impl GetProperty);

plain_property!(SecondarySubEnd: f64 = c"secondary-sub-end"; impl GetProperty);

// FIXME
// plain_property!(SubLines: () = c"sub-lines"; impl GetProperty);

// FIXME
// plain_property!(SecondarySubLines: () = c"secondary-sub-lines"; impl GetProperty);

plain_property!(VideoBitrate: i64 = c"video-bitrate"; impl GetProperty);

plain_property!(AudioBitrate: i64 = c"audio-bitrate"; impl GetProperty);

plain_property!(SubBitrate: i64 = c"sub-bitrate"; impl GetProperty);

plain_property!(Focused: bool = c"focused"; impl GetProperty);

// FIXME
// plain_property!(DisplayNames: () = c"display-names"; impl GetProperty);

plain_property!(DisplayFps: f64 = c"display-fps"; impl GetProperty);

plain_property!(EstimatedDisplayFps: f64 = c"estimated-display-fps"; impl GetProperty);

plain_property!(VsyncJitter: f64 = c"vsync-jitter"; impl GetProperty);

plain_property!(DisplayHidpiScale: f64 = c"display-hidpi-scale"; impl GetProperty);

plain_property!(AmbientLight: f64 = c"ambient-light"; impl GetProperty);

// FIXME
// plain_property!(WorkingDirectory: () = c"working-directory"; impl GetProperty);

plain_property!(CurrentWatchLaterDir: CString = c"current-watch-later-dir"; impl GetProperty);

// FIXME
// plain_property!(ProtocolList: () = c"protocol-list"; impl GetProperty);

// FIXME
// plain_property!(DecoderList: () = c"decoder-list"; impl GetProperty);

// FIXME
// plain_property!(EncoderList: () = c"encoder-list"; impl GetProperty);

// FIXME
// plain_property!(DemuxerLavfList: () = c"demuxer-lavf-list"; impl GetProperty);

// FIXME
// plain_property!(InputKeyList: () = c"input-key-list"; impl GetProperty);

plain_property!(MpvVersion: CString = c"mpv-version"; impl GetProperty);

plain_property!(MpvConfiguration: CString = c"mpv-configuration"; impl GetProperty);

plain_property!(FfmpegVersion: CString = c"ffmpeg-version"; impl GetProperty);

plain_property!(LibassVersion: i64 = c"libass-version"; impl GetProperty);

plain_property!(LibplaceboVersion: CString = c"libplacebo-version"; impl GetProperty);

plain_property!(SubrandrVersion: CString = c"subrandr-version"; impl GetProperty);

plain_property!(Platform: CString = c"platform"; impl GetProperty);

// FIXME
// plain_property!(Options: () = c"options"; impl GetProperty);

// FIXME
// plain_property!(FileLocalOptions: () = c"file-local-options"; impl GetProperty);

// FIXME
// plain_property!(OptionInfo: () = c"option-info"; impl GetProperty);

// FIXME
// plain_property!(PropertyList: () = c"property-list"; impl GetProperty);

// FIXME
// plain_property!(ProfileList: () = c"profile-list"; impl GetProperty);

// FIXME
// plain_property!(CommandList: () = c"command-list"; impl GetProperty);

// FIXME
// plain_property!(InputBindings: () = c"input-bindings"; impl GetProperty);

// FIXME
// plain_property!(MenuData: () = c"menu-data"; impl GetProperty);

// FIXME
// plain_property!(DefaultMenu: () = c"default-menu"; impl GetProperty);

// FIXME
// plain_property!(UserData: () = c"user-data"; impl GetProperty);

// FIXME
// plain_property!(TermSize: () = c"term-size"; impl GetProperty);

// FIXME
// plain_property!(Clipboard: () = c"clipboard"; impl GetProperty);

plain_property!(CurrentClipboardBackend: CString = c"current-clipboard-backend"; impl GetProperty);

