use super::ContextDimension;

impl ContextDimension {
    #[inline]
    pub fn update_font_size(&mut self, font_size: f32) {
        self.font_size = font_size;
        self.scaled_font_size = font_size * self.dimension.scale;
    }

    #[inline]
    pub fn update_scale(&mut self, scale: f32) {
        self.dimension.scale = scale;
        self.scaled_font_size = self.font_size * scale;
    }

    #[inline]
    pub fn rebaseline_font_size(&mut self, font_size: f32) {
        self.font_size = font_size;
        self.original_font_size = font_size;
        self.scaled_font_size = font_size * self.dimension.scale;
    }

    #[inline]
    pub fn increase_font_size(&mut self) -> bool {
        if self.font_size < 100.0 {
            self.update_font_size(self.font_size + 1.0);
            true
        } else {
            false
        }
    }

    #[inline]
    pub fn decrease_font_size(&mut self) -> bool {
        if self.font_size > 6.0 {
            self.update_font_size(self.font_size - 1.0);
            true
        } else {
            false
        }
    }

    #[inline]
    pub fn reset_font_size(&mut self) -> bool {
        if (self.font_size - self.original_font_size).abs() > f32::EPSILON {
            self.update_font_size(self.original_font_size);
            true
        } else {
            false
        }
    }
}
