const PADDING: u32 = 1;

#[derive(Debug, Clone, Copy, Default)]
pub struct AtlasShelf {
    x: u32,
    y: u32,
    height: u32,
}

impl AtlasShelf {
    pub fn place(
        &mut self,
        size: u32,
        width: u32,
        height: u32,
    ) -> Option<(u32, u32)> {
        if self.x + width > size {
            self.x = 0;
            self.y += self.height + PADDING;
            self.height = 0;
        }

        if width > size || self.y + height > size {
            return None;
        }

        let position = (self.x, self.y);

        self.x += width + PADDING;
        self.height = self.height.max(height);
        Some(position)
    }
}
