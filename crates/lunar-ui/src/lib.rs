//! UI framework for LunarOS.
//!
//! This crate provides the UI framework for LunarOS. It handles
//! layout management, event handling, and theming for the
//! desktop environment.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use alloc::vec::Vec;
use core::fmt;

use lunar_graphics::Color;

/// UI layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDirection {
    /// Horizontal layout.
    Horizontal,
    /// Vertical layout.
    Vertical,
}

/// UI alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Align to the start.
    Start,
    /// Align to the center.
    Center,
    /// Align to the end.
    End,
}

/// UI event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiEvent {
    /// Mouse click event.
    Click,
    /// Mouse hover event.
    Hover,
    /// Key press event.
    KeyPress,
    /// Key release event.
    KeyRelease,
    /// Focus gained event.
    FocusGained,
    /// Focus lost event.
    FocusLost,
    /// Paint event.
    Paint,
}

/// Widget type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetType {
    /// Button widget.
    Button,
    /// Label widget.
    Label,
    /// Text box widget.
    TextBox,
    /// Checkbox widget.
    Checkbox,
    /// Progress bar widget.
    ProgressBar,
    /// Slider widget.
    Slider,
    /// Container widget.
    Container,
    /// Window widget.
    Window,
}

/// Widget rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// The x position.
    pub x: u32,
    /// The y position.
    pub y: u32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

impl Rect {
    /// Creates a new rectangle.
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }

    /// Returns true if the point is inside the rectangle.
    pub fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

/// Widget style.
#[derive(Debug, Clone, Copy)]
pub struct WidgetStyle {
    /// The background color.
    pub background: Color,
    /// The foreground color.
    pub foreground: Color,
    /// The border color.
    pub border: Color,
    /// The border width.
    pub border_width: u32,
    /// The corner radius.
    pub corner_radius: u32,
    /// The padding.
    pub padding: u32,
    /// The margin.
    pub margin: u32,
}

impl WidgetStyle {
    /// Creates a new widget style.
    pub const fn new() -> Self {
        Self {
            background: Color::white(),
            foreground: Color::black(),
            border: Color::black(),
            border_width: 0,
            corner_radius: 0,
            padding: 0,
            margin: 0,
        }
    }
}

/// Widget trait.
pub trait Widget {
    /// Returns the widget type.
    fn widget_type(&self) -> WidgetType;

    /// Returns the widget rectangle.
    fn rect(&self) -> Rect;

    /// Sets the widget rectangle.
    fn set_rect(&mut self, rect: Rect);

    /// Returns the widget style.
    fn style(&self) -> &WidgetStyle;

    /// Sets the widget style.
    fn set_style(&mut self, style: WidgetStyle);

    /// Handles a UI event.
    fn handle_event(&mut self, event: UiEvent) -> bool;

    /// Paints the widget.
    fn paint(&self, buffer: &mut [u32], pitch: u32);
}

/// Button widget.
pub struct Button {
    /// The button rectangle.
    pub rect: Rect,
    /// The button style.
    pub style: WidgetStyle,
    /// The button text.
    pub text: &'static str,
    /// Whether the button is pressed.
    pub pressed: bool,
}

impl Button {
    /// Creates a new button.
    pub const fn new(text: &'static str, rect: Rect) -> Self {
        Self {
            rect,
            style: WidgetStyle::new(),
            text,
            pressed: false,
        }
    }
}

impl Widget for Button {
    fn widget_type(&self) -> WidgetType {
        WidgetType::Button
    }

    fn rect(&self) -> Rect {
        self.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn set_style(&mut self, style: WidgetStyle) {
        self.style = style;
    }

    fn handle_event(&mut self, event: UiEvent) -> bool {
        match event {
            UiEvent::Click => {
                self.pressed = !self.pressed;
                true
            }
            _ => false,
        }
    }

    fn paint(&self, buffer: &mut [u32], pitch: u32) {
        let bg = if self.pressed {
            Color::rgb(200, 200, 200)
        } else {
            self.style.background
        };

        for y in 0..self.rect.height {
            for x in 0..self.rect.width {
                let px = self.rect.x + x;
                let py = self.rect.y + y;
                let offset = (py * pitch + px) as usize;
                if offset < buffer.len() {
                    buffer[offset] = bg.to_rgba();
                }
            }
        }
    }
}

/// Label widget.
pub struct Label {
    /// The label rectangle.
    pub rect: Rect,
    /// The label style.
    pub style: WidgetStyle,
    /// The label text.
    pub text: &'static str,
}

impl Label {
    /// Creates a new label.
    pub const fn new(text: &'static str, rect: Rect) -> Self {
        Self {
            rect,
            style: WidgetStyle::new(),
            text,
        }
    }
}

impl Widget for Label {
    fn widget_type(&self) -> WidgetType {
        WidgetType::Label
    }

    fn rect(&self) -> Rect {
        self.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn set_style(&mut self, style: WidgetStyle) {
        self.style = style;
    }

    fn handle_event(&mut self, _event: UiEvent) -> bool {
        false
    }

    fn paint(&self, buffer: &mut [u32], pitch: u32) {
        for y in 0..self.rect.height {
            for x in 0..self.rect.width {
                let px = self.rect.x + x;
                let py = self.rect.y + y;
                let offset = (py * pitch + px) as usize;
                if offset < buffer.len() {
                    buffer[offset] = self.style.foreground.to_rgba();
                }
            }
        }
    }
}

/// Container widget.
pub struct Container {
    /// The container rectangle.
    pub rect: Rect,
    /// The container style.
    pub style: WidgetStyle,
    /// The child widgets.
    pub children: Vec<Box<dyn Widget>>,
}

impl Container {
    /// Creates a new container.
    pub const fn new(rect: Rect) -> Self {
        Self {
            rect,
            style: WidgetStyle::new(),
            children: Vec::new(),
        }
    }

    /// Adds a child widget.
    pub fn add_child(&mut self, child: Box<dyn Widget>) {
        self.children.push(child);
    }
}

impl Widget for Container {
    fn widget_type(&self) -> WidgetType {
        WidgetType::Container
    }

    fn rect(&self) -> Rect {
        self.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    fn style(&self) -> &WidgetStyle {
        &self.style
    }

    fn set_style(&mut self, style: WidgetStyle) {
        self.style = style;
    }

    fn handle_event(&mut self, event: UiEvent) -> bool {
        for child in &mut self.children {
            if child.handle_event(event) {
                return true;
            }
        }
        false
    }

    fn paint(&self, buffer: &mut [u32], pitch: u32) {
        for y in 0..self.rect.height {
            for x in 0..self.rect.width {
                let px = self.rect.x + x;
                let py = self.rect.y + y;
                let offset = (py * pitch + px) as usize;
                if offset < buffer.len() {
                    buffer[offset] = self.style.background.to_rgba();
                }
            }
        }
        for child in &self.children {
            child.paint(buffer, pitch);
        }
    }
}

/// Initializes the UI framework.
pub fn init() {
    log::info!("UI framework initialized");
}
