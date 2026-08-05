# LunarOS Window System

## Overview

The window system manages window creation, stacking, focus, and events for the LunarOS desktop environment. It provides a native windowing system without relying on external window managers.

## Architecture

```
┌─────────────────────────────────────────┐
│            Applications                   │
├─────────────────────────────────────────┤
│  Window API │ Event Handling            │
├─────────────────────────────────────────┤
│  Window Manager │ Compositor            │
├─────────────────────────────────────────┤
│  Display Server │ Framebuffer            │
└─────────────────────────────────────────┘
```

## Window Management

### Window Creation

Windows are created through the window manager API. Each window has:
- A unique window ID
- A title bar
- A client area for application content
- A frame with border and shadow
- Minimize, maximize, and close buttons

### Window States

| State | Description |
|-------|-------------|
| Normal | Window at its default size and position |
| Maximized | Window fills the entire screen |
| Minimized | Window is iconified in the taskbar |
| Fullscreen | Window covers the entire screen without decorations |
| Floating | Window is not managed by the window manager |

### Window Stacking

Windows are stacked in a z-order. The window manager manages:
- Window activation (focus)
- Window raising and lowering
- Window layering (always-on-top, normal, desktop)

### Focus Management

The window manager handles keyboard focus:
- Click-to-focus
- Focus follows mouse (optional)
- Focus stealing prevention
- Active window highlighting

### Window Events

The window system generates events for:
- Window creation and destruction
- Window resize and move
- Focus changes
- Mouse and keyboard input
- Paint requests
- Close requests

## Window API

```rust
// Create a new window
let window = Window::new("My App", 100, 100, 800, 600);

// Set window title
window.set_title("New Title");

// Resize window
window.resize(1024, 768);

// Move window
window.move_to(200, 200);

// Show/hide window
window.show();
window.hide();

// Maximize/restore window
window.maximize();
window.restore();

// Minimize window
window.minimize();

// Close window
window.close();
```

## Compositor Integration

The window system integrates with the compositor for:
- Alpha blending of window contents
- Shadow rendering
- Blur effects behind transparent windows
- Smooth window animations
- VSync for tear-free rendering

## Multi-Monitor Support

The window system supports multiple monitors:
- Windows can be placed on any monitor
- Per-monitor DPI scaling
- Monitor hotplug detection
- Display arrangement configuration