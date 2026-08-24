use std::sync::Arc;

use glam::vec3;
use glam::Mat4;
use glam::Quat;
use thiserror::Error;
use winit::event_loop::EventLoop;
use winit::window::Window;
use winit::window::WindowBuilder;

use super::vulkan;
use super::vulkan::VulkanContext;

pub(crate) struct Renderer {
    pub(crate) window: Arc<Window>,
    vulkan: VulkanContext,
    projection: Mat4,
    view: Mat4,
}

impl Renderer {
    pub(crate) fn new(event_loop: &EventLoop<()>) -> Result<Self, Error> {
        let window = WindowBuilder::new()
            .with_title("Woody Engine")
            .build(event_loop)?;
        let window = Arc::new(window);

        let vulkan_context = VulkanContext::new(event_loop, window.clone())?;

        let width = window.inner_size().width as f32;
        let height = window.inner_size().height as f32;

        let perspective = Mat4::perspective_rh_gl(45_f32.to_radians(), width / height, 0.1, 1000.0);

        Ok(Self {
            window,
            vulkan: vulkan_context,
            projection: perspective,
            view: Mat4::IDENTITY,
        })
    }

    /// Handles window resizes.
    pub(crate) fn resize(&mut self) {
        self.vulkan.recreate_swapchain = true;

        let width = self.window.inner_size().width as f32;
        let height = self.window.inner_size().height as f32;

        self.projection =
            Mat4::perspective_rh_gl(45_f32.to_radians(), width / height, 0.1, 1000.0);
    }

    pub fn set_view(&mut self, view: Mat4) {
        self.view = view;
    }

    pub(crate) fn draw_frame(&mut self) -> Result<(), Error> {
        match self.vulkan.begin_frame() {
            Ok(_) => {}

            Err(vulkan::Error::Unpresentable) => {
                log::debug!("Skipping frame");
                return Ok(());
            }

            err @ Err(_) => {
                log::error!("Error begining frame {:?}", err);
                err?
            }
        };

        // TEMPORARY: test object.
        let scale = vec3(1.0, 1.0, 1.0) * 10.0;
        let rotation = Quat::IDENTITY;
        let translation = vec3(0.0, 0.0, -30.0);
        let model = Mat4::from_scale_rotation_translation(scale, rotation, translation);

        self.vulkan.update_global_state(self.projection, self.view)?;
        self.vulkan.update_object(model)?;

        match self.vulkan.end_frame() {
            Ok(_) | Err(vulkan::Error::Unpresentable) => {}

            err @ Err(_) => {
                log::error!("Error ending frame {:?}", err);
                err?
            }
        }

        Ok(())
    }
}

#[derive(Debug, Error)]
pub(crate) enum Error {
    /// Error that happens when creating a window.
    #[error("Could not create Window: {0}")]
    WindowCreation(#[from] winit::error::OsError),

    #[error("The graphics backend failed: {0}")]
    Graphics(#[from] super::vulkan::Error),
}
