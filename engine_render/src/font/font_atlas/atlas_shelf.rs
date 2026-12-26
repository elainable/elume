const PADDING: u32 = 1;

#[derive(Debug, Clone, Copy)]
pub struct AtlasShelf {
    x: u32,
    y: u32,
    height: u32,
}

impl Default for AtlasShelf {
    fn default() -> Self {
        Self {
            x: PADDING,
            y: PADDING,
            height: 0,
        }
    }
}

impl AtlasShelf {
    pub fn place(
        &mut self,
        size: u32,
        width: u32,
        height: u32,
    ) -> Option<(u32, u32)> {
        if self.x + width + PADDING > size {
            self.x = PADDING;
            self.y += self.height + PADDING;
            self.height = 0;
        }

        if width + PADDING * 2 > size || self.y + height + PADDING > size {
            return None;
        }

        let position = (self.x, self.y);

        self.x += width + PADDING;
        self.height = self.height.max(height);
        Some(position)
    }
}
