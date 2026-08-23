use std::sync::Arc;

use ash::vk;

use super::device::Device;
use super::renderpass::RenderPass;
use super::swapchain::SwapchainContext;
use super::Error;

/// Vulkan abstraction to Framebuffer.
pub struct Framebuffer {
    pub handle: vk::Framebuffer,
    device: Arc<Device>,
}

impl Drop for Framebuffer {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_framebuffer(self.handle, None);
        }
    }
}

impl Framebuffer {
    /// Creates a new instance of [`Framebuffer`].
    pub fn new(
        device: Arc<Device>,
        renderpass: &RenderPass,
        extent: [u32; 2],
        attachments: &[vk::ImageView],
    ) -> Result<Self, Error> {
        let create_info = vk::FramebufferCreateInfo::builder()
            .render_pass(renderpass.handle)
            .attachments(attachments)
            .width(extent[0])
            .height(extent[1])
            .layers(1);

        let framebuffer = unsafe { device.create_framebuffer(&create_info, None)? };

        Ok(Self {
            handle: framebuffer,
            device,
        })
    }
}

pub fn generate_framebuffers(
    device: &Arc<Device>,
    renderpass: &RenderPass,
    swapchain: &SwapchainContext,
) -> Result<Vec<Framebuffer>, Error> {
    log::debug!(
        "Creating framebuffers for {} image views",
        swapchain.image_views.len()
    );

    swapchain
        .image_views
        .iter()
        .map(|image_view| {
            Framebuffer::new(
                device.clone(),
                renderpass,
                [swapchain.extent.width, swapchain.extent.height],
                &[*image_view, swapchain.depth_attachment.view],
            )
        })
        .collect::<Result<Vec<_>, _>>()
}
