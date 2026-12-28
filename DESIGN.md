# Monnid Design System

Version 1.1

## 1. Design Principles

Monnid is a desktop development environment designed for
focus, clarity, precision and long working sessions.

- Keep the editor visually dominant.
- Minimize unnecessary visual elements.
- Use consistent spacing and typography.
- Prefer subtle borders over decorative shadows.
- Keep interactions predictable.
- Preserve keyboard accessibility.
- Support high-density displays.
- Respect reduced motion preferences.
- Avoid unnecessary animations.
- Adapt to available window dimensions.

## 2. Color System

### Graphite

| Token | Value |
|---|---|
| orange | #FFAA62 |
| focus | #FF505A |
| active_line | #232429 |
| guide | #34363D |
| gutter | #838894 |
| input | #101114 |
| background | #0B0C0F |
| editor | #151619 |
| surface | #1B1D21 |
| surface_raised | #24262C |
| surface_hover | #32343C |
| surface_pressed | #48262B |
| border | #34363E |
| border_strong | #4B4F59 |
| text_primary | #F1F2F5 |
| text_secondary | #B8BCC6 |
| text_disabled | #898F9B |
| accent | #FF6972 |
| accent_hover | #FF949B |
| accent_pressed | #FFC7C8 |
| selection | #50282F |
| success | #71D49B |
| warning | #EBC074 |
| error | #FF717B |
| information | #8BBFFF |

### Paper

| Token | Value |
|---|---|
| orange | #A84C0D |
| focus | #126CC7 |
| active_line | #EDF5FF |
| guide | #D7DFEA |
| gutter | #68768B |
| input | #FFFFFF |
| background | #E9EBEF |
| editor | #FFFFFF |
| surface | #F3F4F7 |
| surface_raised | #E8EBF0 |
| surface_hover | #DCE5F1 |
| surface_pressed | #CAD7E8 |
| border | #CACFD8 |
| border_strong | #ADB6C3 |
| text_primary | #1A1D24 |
| text_secondary | #495465 |
| text_disabled | #677284 |
| accent | #145DA9 |
| accent_hover | #0F4E93 |
| accent_pressed | #0C427E |
| selection | #D6E7FC |
| success | #17744D |
| warning | #926200 |
| error | #B91E39 |
| information | #145DA9 |

## 3. Typography

| Role | Font | Size | Weight | Line height |
|---|---|---:|---:|---:|
| Caption | Inter | 11 | 400 | 16 |
| Secondary | Inter | 12 | 400 | 18 |
| Body | Inter | 13 | 400 | 20 |
| Button | Inter | 13 | 500 | 20 |
| Heading | Inter | 16 | 600 | 24 |
| Title | Inter | 20 | 600 | 28 |
| Brand | Inter | 32 | 600 | 40 |
| Editor | Cascadia Mono | 16 | 400 | 23 |
| Terminal | Cascadia Mono | 13 | 400 | 19 |

Use logical pixels for all dimensions.

Provide system font fallback and Unicode support.

Allow independent editor and interface font settings.

## 4. Spacing

The base spacing unit is 4 logical pixels.

| Token | Value |
|---|---:|
| space_0 | 0 |
| space_1 | 4 |
| space_2 | 8 |
| space_3 | 12 |
| space_4 | 16 |
| space_5 | 20 |
| space_6 | 24 |
| space_8 | 32 |
| space_10 | 40 |
| space_12 | 48 |
| space_16 | 64 |

## 5. Geometry

| Token | Value |
|---|---:|
| border_width | 1 |
| focus_width | 2 |
| radius_small | 3 |
| radius_button | 5 |
| radius_input | 5 |
| radius_menu | 8 |
| radius_dialog | 10 |
| icon_small | 14 |
| icon_default | 16 |
| icon_large | 20 |
| button_height | 30 |
| input_height | 32 |
| tab_height | 34 |
| toolbar_height | 40 |
| status_height | 24 |
| activity_bar_width | 44 |
| sidebar_width | 248 |
| assistant_width | 320 |
| bottom_panel_height | 220 |

## 6. Layout

The workspace consists of six primary regions.

- Top toolbar
- Activity bar
- Left sidebar
- Editor area
- Right sidebar
- Bottom panel

A status bar occupies the bottom edge of the window.

Panels must support resizing, hiding and restoration.

The editor receives all remaining available space.

Collapse secondary panels when space is limited.

Preserve panel dimensions between sessions.

Respect native window decorations and platform conventions.

## 7. Interactive States

Every interactive component must support applicable states.

- Default
- Hovered
- Pressed
- Focused
- Selected
- Disabled

Use a two-pixel focus border on inputs. Use the warning color for invalid values.

Use background changes for hover feedback.

Use stronger surface colors for pressed states.

Disabled controls must prevent interaction.

Never communicate errors through color alone.

## 8. Motion

All durations are measured in milliseconds.

| Interaction | Duration |
|---|---:|
| Hover | 100 |
| Press | 70 |
| Tab switch | 120 |
| Menu opening | 140 |
| Panel opening | 180 |
| Dialog opening | 180 |
| Notification | 160 |
| Brand appearance | 200 |

Default easing is cubic-bezier(0.2, 0, 0, 1).

Animations must never delay text input or commands.

Disable nonessential motion when reduced motion is enabled.

Avoid continuous animations while idle.

Do not introduce artificial startup delays.

## 9. Iconography

Use consistent vector icons.

- Default canvas of 16 by 16 logical pixels
- Consistent stroke thickness
- Rounded line caps
- Rounded line joins
- Optical alignment
- Monochrome appearance by default
- Semantic colors when necessary

Provide tooltips for icon-only controls.

## 10. Editor Themes

Graphite and Paper are available in 0.1.1. The complete planned set includes

- Monnid Graphite
- Monnid Midnight
- Monnid Ash
- Monnid Paper
- Monnid Contrast

The current editor follows the interface theme. Independent selection is planned.

Each scheme must define colors for syntax tokens,
diagnostics, selections, cursors, active lines,
indentation guides and version control changes.

Support preview, import, export and customization.

## 11. Accessibility

Support complete keyboard navigation.

Provide visible focus indicators.

Maintain a minimum contrast ratio of 4.5:1 for normal text
and 3:1 for large text.

Support interface scaling and adjustable font sizes.

Respect system accessibility preferences.

Allow animations to be disabled.

Avoid fixed text widths for translated content.

## 12. Localization

Keep user-facing strings outside application logic.

Use English as the fallback language.

Support automatic system language detection.

Allow language switching through application settings.

Support Unicode and locale-specific plural rules.

## 13. Brand Identity

The Monnid symbol combines the letters M and D
into a single geometric monogram.

The right vertical stroke of M forms the stem of D.

Use two four-pointed sparks of different sizes
in the upper-right region.

| Property | Value |
|---|---|
| Background | #09090B |
| Monogram | #F4F4F5 |
| Master canvas | 1024 x 1024 |
| Symbol width | 62% |
| Master format | SVG |

Provide a simplified symbol for small sizes.

Export PNG, ICO and ICNS assets from the vector master.

Avoid gradients, glow, metallic effects and excessive detail.