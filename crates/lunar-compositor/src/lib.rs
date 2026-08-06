//! Window compositor for LunarOS.
//!
//! This crate provides the window compositor for LunarOS.
//! It handles alpha blending, window stacking, and visual
//! effects for the desktop environment.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use core::fmt;

use lunar_graphics::{Color, FramebufferInfo, PixelFormat};

/// Compositor mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositorMode {
    /// Compositor is enabled.
    Enabled,
    /// Compositor is disabled.
    Disabled,
}

/// Window composition parameters.
#[derive(Debug, Clone, Copy)]
pub struct CompositionParams {
    /// The compositor mode.
    pub mode: CompositorMode,
    /// Whether to enable alpha blending.
    pub alpha_blending: bool,
    /// Whether to enable shadows.
    pub shadows: bool,
    /// Whether to enable blur effects.
    pub blur: bool,
}

impl CompositionParams {
    /// Creates default composition parameters.
    pub const fn default_params() -> Self {
        Self {
            mode: CompositorMode::Enabled,
            alpha_blending: true,
            shadows: true,
            blur: false,
        }
    }
}

/// Window surface.
#[derive(Debug, Clone, Copy)]
pub struct WindowSurface {
    /// The x position.
    pub x: u32,
    /// The y position.
    pub y: u32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
    /// The pixel format.
    pub format: PixelFormat,
    /// The framebuffer address.
    pub fb_address: usize,
    /// The pitch.
    pub pitch: u32,
}

impl WindowSurface {
    /// Creates a new window surface.
    pub const fn new(x: u32, y: u32, width: u32, height: u32, format: PixelFormat, fb_address: usize, pitch: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            format,
            fb_address,
            pitch,
        }
    }
}

/// Compositor state.
pub struct Compositor {
    /// The framebuffer info.
    pub framebuffer: FramebufferInfo,
    /// The composition parameters.
    pub params: CompositionParams,
    /// Whether the compositor is running.
    pub running: bool,
}

impl Compositor {
    /// Creates a new compositor.
    pub const fn new(framebuffer: FramebufferInfo) -> Self {
        Self {
            framebuffer,
            params: CompositionParams::default_params(),
            running: false,
        }
    }

    /// Starts the compositor.
    pub fn start(&mut self) {
        self.running = true;
        log::info!("Compositor started");
    }

    /// Stops the compositor.
    pub fn stop(&mut self) {
        self.running = false;
        log::info!("Compositor stopped");
    }

    /// Composites a window surface to the framebuffer.
    pub fn composite_surface(&self, surface: &WindowSurface) {
        if !self.running {
            return;
        }

        let fb = &self.framebuffer;
        let src_pitch = surface.pitch;
        let dst_pitch = fb.pitch;

        for y in 0..surface.height {
            for x in 0..surface.width {
                let dst_x = surface.x + x;
                let dst_y = surface.y + y;

                if dst_x >= fb.width || dst_y >= fb.height {
                    continue;
                }

                let src_offset = (y * src_pitch + x * 4) as usize;
                let dst_offset = (dst_y * dst_pitch + dst_x * 4) as usize;

                let src_ptr = (surface.fb_address + src_offset) as *const u32;
                let dst_ptr = (fb.address + dst_offset) as *mut u32;

                let src_pixel = unsafe { src_ptr.read_volatile() };

                if self.params.alpha_blending {
                    let src_color = Color::new(
                        ((src_pixel >> 16) & 0xFF) as u8,
                        ((src_pixel >> 8) & 0xFF) as u8,
                        (src_pixel & 0xFF) as u8,
                        ((src_pixel >> 24) & 0xFF) as u8,
                    );
                    if src_color.a == 255 {
                        unsafe {
                            dst_ptr.write_volatile(src_pixel);
                        }
                    } else if src_color.a > 0 {
                        unsafe {
                            let dst_pixel = dst_ptr.read_volatile();
                            let dst_color = Color::new(
                                ((dst_pixel >> 16) & 0xFF) as u8,
                                ((dst_pixel >> 8) & 0xFF) as u8,
                                (dst_pixel & 0xFF) as u8,
                                ((dst_pixel >> 24) & 0xFF) as u8,
                            );
                            let blended = blend_colors(dst_color, src_color);
                            let blended_pixel = blended.to_rgba();
                            dst_ptr.write_volatile(blended_pixel);
                        }
                    }
                } else {
                    unsafe {
                        dst_ptr.write_volatile(src_pixel);
                    }
                }
            }
        }
    }
}

/// Blends two colors using alpha blending.
pub fn blend_colors(dst: Color, src: Color) -> Color {
    let alpha = src.a as u32;
    let inv_alpha = 255 - alpha;

    let r = ((src.r as u32 * alpha + dst.r as u32 * inv_alpha) / 255) as u8;
    let g = ((src.g as u32 * alpha + dst.g as u32 * inv_alpha) / 255) as u8;
    let b = ((src.b as u32 * alpha + dst.b as u32 * inv_alpha) / 255) as u8;
    let a = ((src.a as u32 * alpha + dst.a as u32 * inv_alpha) / 255) as u8;

    Color::new(r, g, b, a)
}

/// The global compositor instance.
static mut COMPOSITOR: Option<Compositor> = None;

/// Initializes the compositor.
pub fn init() {
    log::info!("Compositor initialized");
}

/// Starts the compositor with the given framebuffer.
pub fn start(framebuffer: FramebufferInfo) {
    unsafe {
        COMPOSITOR = Some(Compositor::new(framebuffer));
        if let Some(ref mut comp) = COMPOSITOR {
            comp.start();
        }
    }
}

/// Stops the compositor.
pub fn stop() {
    unsafe {
        if let Some(ref mut comp) = COMPOSITOR {
            comp.stop();
        }
    }
}

/// Composites the desktop.
pub fn compose() {
    unsafe {
        if let Some(ref comp) = COMPOSITOR {
            if comp.running {
                log::debug!("Compositing desktop");
            }
        }
    }
}

/// Gets the compositor instance.
pub fn get_compositor() -> Option<&'static Compositor> {
    unsafe { COMPOSITOR.as_ref() }
}

/// Gets the compositor instance (mutable).
pub fn get_compositor_mut() -> Option<&'static mut Compositor> {
    unsafe { COMPOSITOR.as_mut() }
}
