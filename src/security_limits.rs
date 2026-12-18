use libheif_sys as lh;

/// Security limits.
///
/// If you set a limit to 0, the limit is disabled.
#[derive(Clone, Copy)]
pub struct SecurityLimits {
    inner: lh::heif_security_limits,
}

impl Default for SecurityLimits {
    fn default() -> Self {
        let inner_ptr = unsafe { lh::heif_get_global_security_limits() };
        Self::from_inner(inner_ptr)
    }
}

impl SecurityLimits {
    /// Returns a new instance with default values of limits.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a set of fully disabled security limits.
    /// Use with care and only after user confirmation.
    #[cfg(feature = "v1_20")]
    pub fn new_disabled() -> Self {
        let inner_ptr = unsafe { lh::heif_get_disabled_security_limits() };
        Self::from_inner(inner_ptr)
    }

    pub(crate) fn from_inner(inner_ptr: *const lh::heif_security_limits) -> Self {
        if inner_ptr.is_null() {
            panic!("SecurityLimits::from_inner() was called with the null pointer");
        }
        // The size of the structure in libheif is equal to or greater than
        // the size of the structure in this crate. This is because the crate
        // requires linking against at least the version of libheif specified
        // by the corresponding feature (v1_19, v1_20, etc.).
        // So we can just copy the size of this crate's struct.
        let mut inner = unsafe { *inner_ptr };
        // And set version that this crate knows about.
        inner.version = lh::SECURITY_LIMITS_VERSION;
        Self { inner }
    }

    pub(crate) fn as_inner(&self) -> &lh::heif_security_limits {
        &self.inner
    }

    /// Limit on the maximum image size to avoid allocating too much memory.
    /// For example, setting this to 32768^2 pixels = 1 Gigapixels results
    /// in 1.5 GB memory need for YUV-4:2:0 or 4 GB for RGB32.
    pub fn max_image_size_pixels(&self) -> u64 {
        self.inner.max_image_size_pixels
    }

    pub fn set_max_image_size_pixels(&mut self, v: u64) {
        self.inner.max_image_size_pixels = v
    }

    pub fn max_number_of_tiles(&self) -> u64 {
        self.inner.max_number_of_tiles
    }

    pub fn set_max_number_of_tiles(&mut self, v: u64) {
        self.inner.max_number_of_tiles = v
    }

    pub fn max_bayer_pattern_pixels(&self) -> u32 {
        self.inner.max_bayer_pattern_pixels
    }

    pub fn set_max_bayer_pattern_pixels(&mut self, v: u32) {
        self.inner.max_bayer_pattern_pixels = v
    }

    pub fn max_items(&self) -> u32 {
        self.inner.max_items
    }

    pub fn set_max_items(&mut self, v: u32) {
        self.inner.max_items = v
    }

    pub fn max_color_profile_size(&self) -> u32 {
        self.inner.max_color_profile_size
    }

    pub fn set_max_color_profile_size(&mut self, v: u32) {
        self.inner.max_color_profile_size = v
    }

    pub fn max_memory_block_size(&self) -> u64 {
        self.inner.max_memory_block_size
    }

    pub fn set_max_memory_block_size(&mut self, v: u64) {
        self.inner.max_memory_block_size = v
    }

    pub fn max_components(&self) -> u32 {
        self.inner.max_components
    }

    pub fn set_max_components(&mut self, v: u32) {
        self.inner.max_components = v
    }

    pub fn max_iloc_extents_per_item(&self) -> u32 {
        self.inner.max_iloc_extents_per_item
    }

    pub fn set_max_iloc_extents_per_item(&mut self, v: u32) {
        self.inner.max_iloc_extents_per_item = v
    }

    pub fn max_size_entity_group(&self) -> u32 {
        self.inner.max_size_entity_group
    }

    pub fn set_max_size_entity_group(&mut self, v: u32) {
        self.inner.max_size_entity_group = v
    }

    /// For all boxes that are not covered by other limits.
    pub fn max_children_per_box(&self) -> u32 {
        self.inner.max_children_per_box
    }

    pub fn set_max_children_per_box(&mut self, v: u32) {
        self.inner.max_children_per_box = v
    }

    #[cfg(feature = "v1_20")]
    pub fn max_total_memory(&self) -> u64 {
        self.inner.max_total_memory
    }

    #[cfg(feature = "v1_20")]
    pub fn set_max_total_memory(&mut self, v: u64) {
        self.inner.max_total_memory = v
    }

    #[cfg(feature = "v1_20")]
    pub fn max_sample_description_box_entries(&self) -> u32 {
        self.inner.max_sample_description_box_entries
    }

    #[cfg(feature = "v1_20")]
    pub fn set_max_sample_description_box_entries(&mut self, v: u32) {
        self.inner.max_sample_description_box_entries = v
    }

    #[cfg(feature = "v1_20")]
    pub fn max_sample_group_description_box_entries(&self) -> u32 {
        self.inner.max_sample_group_description_box_entries
    }

    #[cfg(feature = "v1_20")]
    pub fn set_max_sample_group_description_box_entries(&mut self, v: u32) {
        self.inner.max_sample_group_description_box_entries = v
    }

    #[cfg(feature = "v1_21")]
    pub fn max_sequence_frames(&self) -> u32 {
        self.inner.max_sequence_frames
    }

    #[cfg(feature = "v1_21")]
    pub fn set_max_sequence_frames(&mut self, v: u32) {
        self.inner.max_sequence_frames = v
    }

    #[cfg(feature = "v1_21")]
    pub fn max_number_of_file_brands(&self) -> u32 {
        self.inner.max_number_of_file_brands
    }

    #[cfg(feature = "v1_21")]
    pub fn set_max_number_of_file_brands(&mut self, v: u32) {
        self.inner.max_number_of_file_brands = v
    }

    #[cfg(feature = "v1_23")]
    pub fn max_bad_pixels(&self) -> u32 {
        self.inner.max_bad_pixels
    }

    #[cfg(feature = "v1_23")]
    pub fn set_max_bad_pixels(&mut self, v: u32) {
        self.inner.max_bad_pixels = v
    }

    #[cfg(feature = "v1_23")]
    pub fn max_iso23001_17_pixel_size_bytes(&self) -> u32 {
        self.inner.max_iso23001_17_pixel_size_bytes
    }

    #[cfg(feature = "v1_23")]
    pub fn set_max_iso23001_17_pixel_size_bytes(&mut self, v: u32) {
        self.inner.max_iso23001_17_pixel_size_bytes = v
    }
}
