use std::sync::Arc;

use ash::vk;
use ash::vk::Extent3D;

use super::buffer::Buffer;
use super::command_buffer::CommandBuffer;
use super::device::Device;
use super::instance::Instance;
use super::Error;

/// Abstraction for the Vulkan Image and ImageView.
pub struct Image {
    pub image: vk::Image,
    pub view: vk::ImageView,
    pub format: vk::Format,
    pub tiling: vk::ImageTiling,
    pub usage: vk::ImageUsageFlags,
    pub aspect_mask: vk::ImageAspectFlags,
    pub extent: Extent3D,
    pub(super) memory: vk::DeviceMemory,
    device: Arc<Device>,
}

pub struct ImageCreateInfo {
    pub image_type: vk::ImageType,
    pub format: vk::Format,
    pub tiling: vk::ImageTiling,
    pub usage: vk::ImageUsageFlags,
    pub aspect_mask: vk::ImageAspectFlags,
    pub extent: Extent3D,
}

impl Image {
    /// Creates a new instance of [`Image`].
    pub fn new(
        instance: &Instance,
        device: Arc<Device>,
        create_info: ImageCreateInfo,
    ) -> Result<Self, Error> {
        let ImageCreateInfo {
            image_type,
            format,
            tiling,
            usage,
            aspect_mask,
            extent,
        } = create_info;

        let image_create_info = vk::ImageCreateInfo::builder()
            .image_type(image_type)
            .format(format)
            .extent(extent)
            .array_layers(1)
            .mip_levels(1)
            .tiling(tiling)
            .usage(usage)
            .samples(vk::SampleCountFlags::TYPE_1)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);

        let image = unsafe { device.create_image(&image_create_info, None)? };

        let device_memory_properties = unsafe {
            instance.get_physical_device_memory_properties(device.physical_device().handle)
        };
        let image_memory_requirements = unsafe { device.get_image_memory_requirements(image) };

        let memory_type_index = device_memory_properties.memory_types
            [..device_memory_properties.memory_type_count as _]
            .iter()
            .enumerate()
            .find(|(index, memory_type)| {
                (1 << index) & image_memory_requirements.memory_type_bits != 0
                    && memory_type.property_flags & vk::MemoryPropertyFlags::DEVICE_LOCAL
                        == vk::MemoryPropertyFlags::DEVICE_LOCAL
            })
            .map(|(index, _)| index)
            .ok_or(Error::NoSuitableMemoryIndex)?;

        let allocate_memory_info = vk::MemoryAllocateInfo::builder()
            .allocation_size(image_memory_requirements.size)
            .memory_type_index(memory_type_index as u32);

        let image_memory = unsafe { device.allocate_memory(&allocate_memory_info, None)? };

        unsafe { device.bind_image_memory(image, image_memory, 0)? };

        let image_view_create_info = vk::ImageViewCreateInfo::builder()
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .image(image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });

        let view = unsafe { device.create_image_view(&image_view_create_info, None)? };

        Ok(Self {
            image,
            view,
            format,
            tiling,
            usage,
            aspect_mask,
            extent,
            memory: image_memory,
            device,
        })
    }

    /// Records an image layout transition into `command_buffer`.
    ///
    /// Only supports the transitions needed for texture uploads:
    /// `UNDEFINED -> TRANSFER_DST_OPTIMAL` and `TRANSFER_DST_OPTIMAL -> SHADER_READ_ONLY_OPTIMAL`.
    pub fn record_transition_layout(
        &self,
        command_buffer: &CommandBuffer,
        old_layout: vk::ImageLayout,
        new_layout: vk::ImageLayout,
    ) -> Result<(), Error> {
        let (src_stage, src_access, dst_stage, dst_access) = match (old_layout, new_layout) {
            (vk::ImageLayout::UNDEFINED, vk::ImageLayout::TRANSFER_DST_OPTIMAL) => (
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::AccessFlags::empty(),
                vk::PipelineStageFlags::TRANSFER,
                vk::AccessFlags::TRANSFER_WRITE,
            ),
            (vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL) => (
                vk::PipelineStageFlags::TRANSFER,
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::AccessFlags::SHADER_READ,
            ),
            _ => return Err(Error::UnsupportedLayoutTransition(old_layout, new_layout)),
        };

        let barrier = vk::ImageMemoryBarrier::builder()
            .old_layout(old_layout)
            .new_layout(new_layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(self.image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: self.aspect_mask,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(src_access)
            .dst_access_mask(dst_access);

        unsafe {
            self.device.cmd_pipeline_barrier(
                command_buffer.handle,
                src_stage,
                dst_stage,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                std::slice::from_ref(&barrier),
            );
        }

        Ok(())
    }

    /// Records a copy of `buffer`'s contents into this image.
    ///
    /// The image must already be in `TRANSFER_DST_OPTIMAL` layout (see
    /// [`Self::record_transition_layout`]). `buffer` should be a staging buffer in
    /// `TRANSFER_SRC` usage holding tightly-packed texel data.
    pub fn record_copy_from_buffer(&self, command_buffer: &CommandBuffer, buffer: &Buffer<u8>) {
        let region = vk::BufferImageCopy::builder()
            .buffer_offset(0)
            // Tightly packed: 0 means "no padding between rows/layers".
            .buffer_row_length(0)
            .buffer_image_height(0)
            .image_subresource(
                vk::ImageSubresourceLayers::builder()
                    .aspect_mask(self.aspect_mask)
                    .mip_level(0)
                    .base_array_layer(0)
                    .layer_count(1)
                    .build(),
            )
            .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
            .image_extent(self.extent);

        unsafe {
            self.device.cmd_copy_buffer_to_image(
                command_buffer.handle,
                buffer.handle,
                self.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                std::slice::from_ref(&region),
            );
        }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_image_view(self.view, None);
            self.device.destroy_image(self.image, None);
            self.device.free_memory(self.memory, None);
        }
    }
}
