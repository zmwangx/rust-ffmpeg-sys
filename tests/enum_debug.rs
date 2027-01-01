//! What `{:?}` prints for FFmpeg's enums and for a struct that holds them.

use ffmpeg_sys_next::*;

#[test]
fn a_value_is_printed_by_its_name() {
    assert_eq!(
        format!("{:?}", AVPixelFormat::AV_PIX_FMT_NV12),
        "AV_PIX_FMT_NV12"
    );
    assert_eq!(format!("{:?}", AVPixelFormat(-1)), "AV_PIX_FMT_NONE");
    assert_eq!(format!("{:?}", AVPixelFormat(9999)), "AVPixelFormat(9999)");
}

/// `AV_CODEC_ID_FIRST_AUDIO` has the same number, but is only a mark in the list.
#[test]
fn the_first_codec_of_a_kind_keeps_its_own_name() {
    assert_eq!(
        format!("{:?}", AVCodecID::AV_CODEC_ID_PCM_S16LE),
        "AV_CODEC_ID_PCM_S16LE"
    );
}

#[test]
fn of_names_with_the_same_number_the_first_is_printed() {
    assert_eq!(
        format!("{:?}", AVColorSpace::AVCOL_SPC_YCOCG),
        "AVCOL_SPC_YCGCO"
    );
}

#[test]
fn flags_are_printed_one_by_one() {
    use AVRounding as R;
    assert_eq!(format!("{:?}", R::AV_ROUND_ZERO), "AV_ROUND_ZERO");
    // 3 is a value of its own, not 1 and 2 together.
    assert_eq!(format!("{:?}", R::AV_ROUND_UP), "AV_ROUND_UP");
    assert_eq!(
        format!("{:?}", R::AV_ROUND_NEAR_INF | R::AV_ROUND_PASS_MINMAX),
        "AV_ROUND_NEAR_INF|AV_ROUND_PASS_MINMAX"
    );
    assert_eq!(format!("{:?}", R(64)), "AVRounding(64)");
    assert_eq!(
        format!("{:?}", R(64 | 8192)),
        "AV_ROUND_PASS_MINMAX|AVRounding(64)"
    );
}

/// An option's type is a number, and its flag for a list of them goes with each.
#[cfg(feature = "ffmpeg_7_0")]
#[test]
fn a_list_option_prints_the_type_of_its_values() {
    use AVOptionType as T;
    assert_eq!(
        format!("{:?}", T::AV_OPT_TYPE_INT64 | T::AV_OPT_TYPE_FLAG_ARRAY),
        "AV_OPT_TYPE_INT64|AV_OPT_TYPE_FLAG_ARRAY"
    );
}

#[test]
fn a_struct_prints_the_names_that_it_holds() {
    let descriptor: AVCodecDescriptor = unsafe { std::mem::zeroed() };
    let printed = format!("{descriptor:?}");
    assert!(
        printed.contains("id: AV_CODEC_ID_NONE, type_: AVMEDIA_TYPE_VIDEO"),
        "{printed}"
    );
}
