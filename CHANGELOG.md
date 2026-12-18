# Change Log

## [Unreleased] - ReleaseDate

### Added

- Added a new method `SecurityLimits::new_disabled` (`v1_20`).

### Changed

- `libheif-sys` updated to version 5.4.0+1.23.7.

### Fixed

- Fixed a bug that caused an incorrect `SecurityLimits` struct version
  to be used when copying the value returned by `libheif`
  ([#39](https://github.com/Cykooz/libheif-rs/issues/39)).

## [3.0.0] - 2026-08-18

### Added

- Added a new feature `v1_23`.
- Added new values of `ColorSpace` enum (`v1_23`):
    - `Custom`
    - `FilterArray`
- Added new values of `Channel` enum (`v1_23`):
    - `Unknown`
- Added new values of `HeifErrorSubCode` enum (`v1_23`):
    - `NclxColrVuiMismatch`
- Added new methods of `DecodingOptions` (`v1_23`).
    - `autocorrect_broken_input`
    - `set_autocorrect_broken_input`
    - `output_image_nclx_profile_passthrough`
    - `set_output_image_nclx_profile_passthrough`
- Added new methods of `SecurityLimits` (`v1_23`).
    - `max_bad_pixels`
    - `set_max_bad_pixels`
    - `max_iso23001_17_pixel_size_bytes`
    - `set_max_iso23001_17_pixel_size_bytes`

### Changed

- **BREAKING**: Enum `ColorSpace` was made `non_exhaustive`.
- `libheif-sys` updated to version 5.3.1+1.23.1.
- `ColorSpace::NonVisual` is deprecated if `v1_23` feature is enabled. Use
  `ColorSpace::Custom` instead.
- Updated version of `vcpkg`.

## [2.7.0] - 2026-02-25

### Added

- Exposed parts of the sequences API from `libheif` v1.20+
  ([#38](https://github.com/Cykooz/libheif-rs/pull/38)):
    - Added `HeifContext` methods:
        - `has_sequence`
        - `sequence_timescale`
        - `sequence_duration`
        - `track_ids`
        - `track`
    - Added struct `Track`.

### Changed

- `libheif-sys` updated to version 5.2.0+1.21.2.
- Updated version of `vcpkg`. Enabled optional codecs (x264, h264-decoder, jpeg)
  that will be installed from `vcpkg`.

## [2.6.1] - 2026-01-17

### Changes

- `libheif-sys` updated to version 5.1.1+1.21.2.

### Fixes

- A couple of tests were fixed.

## [2.6.0] - 2026-01-16

### Added

- Added a new feature `v1_21`.
- For `ColorConversionOptions` was added method `new` and implemented `Default`
  trait.
- Added new values of `HeifErrorCode` enum (`v1_20`):
    - `EndOfSequence`
- Added new values of `HeifErrorSubCode` enum:
    - `NoMoovBox` (`v1_20`)
    - `UnsupportedTrackType` (`v1_21`)
- Added new enum `AlphaCompositionMode` (`v1_20`).
- Added new methods of `DecodingOptions` (`v1_20`).
    - `alpha_composition_mode`
    - `set_alpha_composition_mode`
- Added new methods of `DecodingOptions` (`v1_21`).
    - `ignore_sequence_edit_list`
    - `set_ignore_sequence_edit_list`
    - `output_image_nclx_profile`
    - `set_output_image_nclx_profile`
    - `num_library_threads`
    - `set_num_library_threads`
    - `num_codec_threads`
    - `set_num_codec_threads`
- Added new methods of `SecurityLimits` (`v1_20`):
    - `max_total_memory`
    - `set_max_total_memory`
    - `max_sample_description_box_entries`
    - `set_max_sample_description_box_entries`
    - `max_sample_group_description_box_entries`
    - `set_max_sample_group_description_box_entries`
- Added new methods of `SecurityLimits` (`v1_21`):
    - `max_sequence_frames`
    - `set_max_sequence_frames`
    - `max_number_of_file_brands`
    - `set_max_number_of_file_brands`

### Changes

- `libheif-sys` updated to version 5.1.0+1.21.1.
- `vcpkg` updated to version 2025.12.12.

### Fixes

- Fixed test ``test_raw_color_profile_of_image_handle``.

## [2.5.2] - 2025-12-01

### Fixes

- Fixed integration with the `image` crate
  ([#35](https://github.com/Cykooz/libheif-rs/issues/35)).

## [2.5.1] - 2025-10-21

### Fixes

- Fixed generating documentation on `docs.rs`.

## [2.5.0] - 2025-10-20

### Added

- Added module `integration::image` that allows registering decoder hooks for
  the `image` crate ([#34](https://github.com/Cykooz/libheif-rs/issues/34)).

  You must enable `image` feature to use this module.

## [2.4.0] - 2025-09-11

### Changes

- Marked `Reader::read` method as deprecated, introduced `Reader::read_exact`
  as its replacement.

### Fixes

- Fixed implementation of the `Reader::read` method for `StreamReader` struct.

## [2.3.0] - 2025-08-07

### Added

- Added a new feature `v1_20`.

### Changes

- `libheif-sys` updated to version 5.0.0+1.20.2.
- `vcpkg` updated to version 2025.07.25.

## [2.2.0] - 2025-04-09

### Added

- Added new methods of `HeifContext`
  ([#32](https://github.com/Cykooz/libheif-rs/issues/32)):
    - `read_file`
    - `read_reader`
    - `read_bytes`

## [2.1.0] - 2025-04-08

### Added

- Added a new feature `v1_19`.
- Added structure `SecurityLimits` (feature `v1_19` is required)
  ([#32](https://github.com/Cykooz/libheif-rs/issues/32)).
- Added methods `HeifContext::security_limits()` and
  `HeifContext::set_security_limits()`
  (feature `v1_19` is required)
  ([#32](https://github.com/Cykooz/libheif-rs/issues/32)).
- Added new values of `HeifErrorCode` enum (`v1_19`):
    - `Canceled`
- Added new values of `HeifErrorSubCode` enum (`v1_19`):
    - `NoAvccBox`
    - `InvalidMiniBox`
    - `UnsupportedEssentialProperty`
- Added new values of `ColorSpace` enum (`v1_19`):
    - `NonVisual`
- Added new values of `Channel` enum (`v1_19`):
    - `FilterArray`
    - `Depth`
    - `Disparity`
- Added new values of `ReaderGrowStatus` enum (`v1_19`):
    - `Error`

### Fixes

- Fixed `README.md` file.

## [2.0.0] - 2025-04-08

### Added

- Added features `v1_17` and `v1_18` to choose a minimal version of supported
  `libheif`.
- Added feature `embedded-libheif` to compile and then link statically the
  embedded sources of `libheif` from the
  `libheif-sys` crate.

### Changes

- **BREAKING**: Features `compile-libheif`, `embedded-libheif-plugins` and
  `use-bindgen` were removed.
- `libheif-sys` updated to version 4.0.0+1.19.7.
- `vcpkg` updated to version 2025.03.19.

## [1.1.0] - 2025-01-23

### Added

- Added `ImageHandle` methods:
    - `auxiliary_images`
    - `auxiliary_type`
    - `add_region_item`
    - `region_items`
- Added struct `AuxiliaryImagesFilter`.
- Added module `regions` with types required to work with HEIF regions.
- Added `HeifContext` methods:
    - `encode_grid`
- Added new values of `CompressionFormat` enum:
    - `HtJ2k`
- Added new values of `HeifErrorSubCode` enum:
    - `NoIspeProperty`
    - `CameraIntrinsicMatrixUndefined`
    - `CameraExtrinsicMatrixUndefined`
    - `InvalidJ2kCodeStream`
    - `NoVvccBox`
    - `NoIcbrBox`
    - `DecompressionInvalidData`
    - `CompressionInitialisationError`
    - `UnsupportedGenericCompressionMethod`
    - `NoMatchingDecoderInstalled`

### Changes

- `libheif-sys` updated to version 3.1.0+1.18.2.
- `vcpkg` updated to version 2025.01.13.

### Fixed

- Fixed use-after-free in `HeifContext::encode_image()` and
  `HeifContext::encode_thumbnail()` methods due to incorrect converting
  `Option<EncodingOptions>` into a pointer.

## [1.0.2] - 2024-05-16

### Fixes

- Fixed error in `libheif-rs::reader::read()` function in case then `libheif`
  calls them with `null` pointer to buffer (fixes Cykooz/libheif-sys#7).

## [1.0.1] - 2024-04-14

### Fixed

- Fixed use-after-free in `LibHeif::decode()` method due to incorrect converting
  `Option<DecodingOptions>` into pointer
  ([#21](https://github.com/Cykooz/libheif-rs/pull/21)).

## [1.0.0] - 2023-11-28

### Added

- Added `ImageMetadata` structure.
- Added `ImageHandle` methods:
    - `metadata_item_uri_type`
    - `all_metadata`
    - `preferred_decoding_colorspace`

### Changes

- `libheif-sys` updated to version 2.1.
- `vcpkg` updated to version 2023.11.20.

### Fixed

- Fix null error message from `libheif` v1.17: `heif_writer` should return
  `heif_error` with non-null pointer to message
  ([#18](https://github.com/Cykooz/libheif-rs/pull/18)).

## [0.22.0] - 2023-09-12

### Added

- Added method `assign_thumbnail` for `HeifContext` structure.
- **BREAKING**: Added default feature `use-bindgen` to control that type of
  binding will be used by `libheif-sys` crate (pre-generated or generated on the
  fly by `bindgen`)

### Fixed

- Fixed creating instance of `ColorProfileType` from instance of
  `heif_color_profile_type` on Windows.

## [0.21.0] - 2023-09-08

### Added

- Added `ColorConversionOptions` structure.
- Added `DecodingOptions` methods:
    - `decoder_id`
    - `set_decoder_id`
    - `color_conversion_options`
    - `set_color_conversion_options`
- Added `EncodingOptions` methods:
    - `color_conversion_options`
    - `set_color_conversion_options`
- Added enums:
    - `ChromaDownsamplingAlgorithm`
    - `ChromaUpsamplingAlgorithm`
- Added `DecoderDescriptor` structure.
- Added method `decoder_descriptors` for `LibHeif` structure.
- Added method `item_id` for `ImageHandle` structure.
- Added `HeifContext` methods:
    - `top_level_image_handles`
    - `encode_thumbnail`
- Added `Image` methods:
    - `pixel_aspect_ratio`
    - `set_pixel_aspect_ratio`
- **BREAKING**: Added new values of `CompressionFormat` enum:
    - `Vvc`
    - `Evc`
    - `Jpeg2000`
    - `Uncompressed`
- **BREAKING**: Added new values of `HeifErrorSubCode` enum:
    - `InvalidRegionData`
    - `InvalidProperty`
    - `ItemReferenceCycle`
    - `EncoderInitialization`
    - `EncoderEncoding`
    - `EncoderCleanup`
    - `TooManyRegions`
- Added support of [cargo-vcpkg](https://crates.io/crates/cargo-vcpkg)
  to install `libheif` with help of `cargo`.

### Changed

- `libheif-sys` updated to version 1.16.
- **BREAKING**: Enums `HeifErrorCode`, `HeifErrorSubCode`, `CompressionFormat`
  marked as `non_exhaustive`

### Fixed

- Fixed conversion of `profile` argument of `Image.set_color_profile_raw`
  method into C-version of this argument.

## [0.20.0] - 2023-06-05

### Fixed

- **BREAKING**: Added lifetime for `HeifContext` structure to exclude "use after
  free" in case it is created from
  `&[u8]`
  ([#13](https://github.com/Cykooz/libheif-rs/issues/13)).

## [0.19.2] - 2023-03-22

### Added

- Added method `HeifContext::set_max_decoding_threads()`.

## [0.19.1] - 2023-03-19

### Fixed

- Fixed `path_to_cstring()` function for building on Windows
  ([#11](https://github.com/Cykooz/libheif-rs/issues/11)).

## [0.19.0] - 2023-03-12

### Added

- Added `LibHeif` structure to initialise internals of `libheif`, load plugins,
  get instances of encoders, decode
  `ImageHandle` into `Image`, get version of linked `libheif`.
- Added `EncoderDescriptor` structure that describe some properties of encoder
  and may be used to get `Encoder` instance from `LibHeif`.
- Added `EncodingOptions::new()` method.

### Changed

- **BREAKING**: Removed method `HeifContext::encoder_for_format()`. Use
  `LibHeif::encoder_for_format()` method instead.
- **BREAKING**: Removed method `ImageHandle::decode()`. Use
  `LibHeif::decode()` method instead.
- **BREAKING**: Lifetime of `Encoder` structure now bounds by lifetime of
  `LibHeif` instance.
- **BREAKING**: Method `Encoder::name()` now returns `String` instead `&str`.
- Structure `DecodingOptions` was exposed in public interface of the crate.

## [0.18.0] - 2023-03-02

### Added

- Added methods `add_generic_metadata()`, `add_exif_metadata()`
  and `add_xmp_metadata()` for `HeifContext`.

### Changed

- **BREAKING**: Changed type of argument `type_filer` of methods
  ``ImageHandle::number_of_metadata_blocks()`` and
  ``ImageHandle::metadata_block_ids()``. Now it must be something that
  implements `Into<FourCC>`. For example -
  `b"Exif"`.
- **BREAKING**: Changed order of arguments of method
  ``ImageHandle::metadata_block_ids()``.

## [0.17.0] - 2023-02-25

### Added

- Added methods `Image::width()` and `Image::height()` for receiving width and
  height of the main image channel (Y in YCbCr, or any in RGB).
- Added method `Image::storage_bits_per_pixel()`. This method returns the number
  of bits used for storage of each pixel.
- Added methods `Image::set_color_profile_raw()` and
  `Image::set_color_profile_nclx()`.
- Added field `storage_bits_per_pixel` into structure `Plane`.
- Added method `ColorProfileRaw::new()`.
- Methods `new` and `set_color_primaries` were added into structure
  `ColorProfileNCLX`.

### Changed

- **BREAKING**: Old methods `Image::width(channel)` and `Image::height(channel)`
  were renamed into `Image::channel_width(channel)`
  and `Image::channel_height(channel)`. The return type of these methods was
  changed from `Result<u32>` to
  `Option<u32>`.
- **BREAKING**: The return type of method `Image::bits_per_pixel()` was changed
  from `Result<u8>` to `Option<u8>`.
- **BREAKING**: Method `Image::bits_per_pixel()` now returns the number of bits
  used for representing the pixel value, which might be smaller than the number
  of bits used in memory.
- **BREAKING**: Fixed typo in name of field `Plane::bits_pre_pixel`. This field
  was renamed into
  `Plane::bits_per_pixel`.
- Structures `Plane` and `Planes` were exposed in public interface of the crate.

## [0.16.0] - 2023-02-16

- `libheif-sys` updated to version 1.14.2.
- Added new value of `HeifErrorCode` enum - `PluginLoadingError`.
- Added new value of `HeifErrorSubCode` enum:
  `UnknownNclxColorPrimaries`, `UnknownNclxTransferCharacteristics`,
  `UnknownNclxMatrixCoefficients`, `UnsupportedHeaderCompressionMethod`,
  `PluginLoadingError`, `PluginIsNotLoaded`, `CannotReadPluginDirectory`,
  `Unknown`.
- Struct `Encoder` exposed in public interface of the crate.
- Added enum `ImageOrientation`.
- Added methods `Encoder::image_orientation()` and
  `Encoder::set_image_orientation()`.
- Added struct `DecodingOptions`.
- Added type `ColorProfleType`.
- Added structs `ColorProfileRaw` and `ColorProfileNCLX`.
- Added methods `Image::color_profile_raw()` and `Image::color_profile_nclx()`.
- Added methods `ImageHandle::color_profile_raw()` and
  `ImageHandle::color_profile_nclx()`.

### Breaking changes

- Argument `ignore_transformations` of `ImageHandle::decode()` method was
  replaced on argument `decoding_options`.
- Removed deprecated methods: `ImageHandle::list_of_depth_image_ids()`,
  `ImageHandle::list_of_thumbnail_ids()`,
  `ImageHandle::list_of_metadata_block_ids()`.

## [0.15.1] - 2022-10-21

- Added method `Encoder::set_parameter_value()`.

## [0.15.0] - 2021-05-12

- `libheif-sys` updated to version 1.12.
- Added new value of `HeifErrorSubCode` enum -
  `WrongTileImagePixelDepth`.
- Added methods:
  `Image::set_premultiplied_alpha()`, `Image::is_premultiplied_alpha()`,
  `ImageHandle::is_premultiplied_alpha()`.

# [0.14.0] - 2021-03-17

- Added new methods:
  `ImageHandle::depth_image_ids()`, `ImageHandle::thumbnail_ids()`,
  `ImageHandle::metadata_block_ids()`.
- Deprecated some methods:
  `ImageHandle::list_of_depth_image_ids()`,
  `ImageHandle::list_of_thumbnail_ids()`,
  `ImageHandle::list_of_metadata_block_ids()`.
- Added new methods for getting top level images from `HeifContext`:
  `HeifContext::top_level_image_ids()`, `HeifContext::image_handle()`.

## [0.13.1] - 2021-02-03

- `libheif-sys` updated to version 1.11.
- Added methods:
  `EncodingOptions::mac_os_compatibility_workaround_no_nclx_profile()`,
  `EncodingOptions::set_mac_os_compatibility_workaround_no_nclx_profile()`.

## [0.13.0] - 2021-01-15

### Breaking changes

- Added new value of `HeifErrorCode` enum -
  `ColorProfileDoesNotExist`.

## [0.12.0] - 2021-01-14

- `libheif-sys` updated to version 1.10.

### Breaking changes

- All fields of `EncodingOptions` struct are made private. Added corresponding
  methods for access to these fields.
- Method `HeifContext::encode_image()` now returns `Result<ImageHandle>`.

## [0.11.0] - 2020-09-26

- `Image` has marked as `Send`.

## [0.10.0] - 2020-08-29

- `libheif-sys` updated to version 1.8.
- Added new compression format - `CompressionFormat::Av1`.
- Added new values of `HeifErrorSubCode` enum:
  `InvalidFractionalNumber`, `InvalidImageSize`,
  `InvalidPixiBox`,  `NoAv1cBox`.

## [0.9.2] - 2020-08-15

- Implemented `std::error::Error` for `HeifError` (paolobarbolini).

## [0.9.1] - 2020-06-16

- Removed `num`, `num-traits` and `num-derive` from dependencies.
- Added `enumn` as dependency.

## [0.9.0] - 2020-02-24

- Updated versions of dependencies.

### Breaking changes

- Added argument `ignore_transformations` into method `ImageHandle::decode()`.

## [0.8.0] - 2019-10-03

- Added method `ImageHandle::set_primary()`.

### Breaking changes

- Removed dependency from `failure` crate.
- Added type `Result<T>` as alias for `std::result::Result<T, HeifError>`.
- `ImageHandle::is_primary_image` method renamed to `ImageHandle::is_primary`.

## [0.7.0] - 2019-08-28

- Separate enums `ColorSpace` and `Chroma` replaced by one complex enum
  `ColorSpace`.
- `libheif-sys` updated to version 1.5.

## [0.6.0] - 2019-07-17

- Added function `check_file_type` that checks file type by it first bytes.

## [0.5.0] - 2019-07-16

- Renamed some values of `HeifErrorCode` and `HeifErrorSubCode` enums.

## [0.4.0] - 2019-06-28

- Added method `HeifContext::read_from_reader()` to create context form any
  object that implements the `Reader` trait.

## [0.3.0] - 2019-06-25

- Specified lifetime of `ImageHandle`. Now it depends on `HeifContext`.
- `HeifContext` implements the `Send` trait now.

## [0.2.1] - 2019-06-24

- Fixed filtering of metadata blocks by type.

## [0.2.0] - 2019-06-18

- Changed URL of the crate documentation.
- Added small example of usage into README.md.
- Changed some enum values and name of methods to comply with the Rust naming
  conventions.
- Methods `Encoder::set_lossless()` and `Encoder::set_lossy_quality()`
  replaced by `Encoder::set_quality()`.
- Added methods `Image::planes()` and `Image::planes_mut()`.

## [0.1.0]

- Initial version.
