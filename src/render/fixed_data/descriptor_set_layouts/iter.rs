use crate::render::{DescriptorSetLayout, DescriptorSetLayouts};
use std::sync::Arc;

impl DescriptorSetLayouts {
    /// Returns an iterator over the descriptor set layouts
    pub fn iter(&self) -> std::slice::Iter<'_, Arc<DescriptorSetLayout>> {
        self.layouts.iter()
    }
}

impl<'a> IntoIterator for &'a DescriptorSetLayouts {
    type Item = &'a Arc<DescriptorSetLayout>;
    type IntoIter = std::slice::Iter<'a, Arc<DescriptorSetLayout>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
