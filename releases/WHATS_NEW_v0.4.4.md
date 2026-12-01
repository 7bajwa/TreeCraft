# What's new in TreeCraft v0.4.4

A big round of workflow, editing and modelling improvements.

---

## Selecting and editing

- **Marquee selection in the graph.** Drag on empty space to box-select nodes. Hold **Shift** to add or remove. Right- or middle-drag pans the graph.
- **Shift-click** adds a node to the selection or takes it out again, in the graph and in the 3D view.
- **Ctrl+A** selects every node. In Instance mode it selects every instance of the selected nodes.
- **Marquee selection in the 3D view.** **Ctrl+drag** picks meshes in Generator mode and instances in Instance mode. **Ctrl+Shift+drag** adds or removes.
- **Edit many nodes at once.** Select several nodes of the same kind:
  - Settings that differ show **"—"**.
  - Whatever you change, including curves, is set on all of them.
- **Duplicate (Ctrl+D)** copies every selected node. A selected chain of nodes stays a chain under the copies.
- **Wires in the graph.** Click a wire to pick it, then press **Delete** to remove it. **Alt-click** removes it at once. A disconnected node stays in the graph, faded, and stops growing until you drag it onto a node again.

## Instances

- **Duplicated instances stay on their parent.** They follow it when the parent changes, and the copy is picked straight away.
- Duplicated and hand-drawn instances can now be **moved, rotated, scaled and deleted**.
- The gizmo moves **every picked instance** together.
- **Transform rows** look like the other settings:
  - Move and Rotate have three X/Y/Z bars on one row, and Scale has one long bar.
  - The gizmo buttons have simple drawn line icons.
- **Viewport gizmos** have soft, thick, see-through bands along their lines and rings. Grab anywhere along a band, not only the dots.

## Properties panel

- **The same layout everywhere:** for branches, leaves, fronds, the Tree node, forces and collisions, and when nothing is selected. Each one has:
  - the name and rename pencil on the left,
  - the Generator / Instance / Hand Draw buttons on the right edge,
  - vertical tabs starting with **☰ All**,
  - a **search box**.
- **Tree node tabs:** Global, Wind, Season, LOD and Export.
- **Nothing selected** shows tabs instead of pop-up windows: All, Home, the Tree's tabs, Lighting, View and Preferences.
- **Forces and collisions** have their own vertical tabs (All, Transform, Force/Collision) and slider rows.
- **Forces list inside a branch:** one row per force, with a checkbox, its name, an amount slider, variance and a curve.
- **Value fields:**
  - **‹ › step arrows** at both ends: 1 for whole numbers, 0.1 (or 0.01 on small ranges) for decimals.
  - Dragging **keeps going past the end of the bar** (Gravity can go past 4). Only limits that make sense stay, like 0 and a share's 1.
  - Counts, steps, segment counts and seeds are now **whole numbers**.
- **The panel resizes freely.** It no longer creeps wider on its own, and it shrinks properly when you drag its edge in. Text that doesn't fit is cut short, and the mode buttons become icons when the panel is narrow.
- **Tooltips** appear quickly on every icon.

## Graph (node) window

- Node names are **small** and shrink when you zoom out.
- The Tree node **no longer shows its name**.
- The force and collision icons sit at **equal distances** from the Tree node.
- **Folding and unfolding** a node keeps its children where they were relative to it.

## Curve editor

- **Pen-tool editing:**
  - Click the curve to add a point, then drag points and their handles.
  - Points are smooth or corner. Switch with Alt+click or the right-click menu (Make smooth / Make sharp now work).
  - Delete removes a point.
- **Parent level:** a hierarchy icon (top left) picks whether a parent curve follows the **parent** or an **ancestor** above it.
- **Presets** are an icon at the top right. **Smooth** is a checkbox with an icon. The X and Y fields are smaller.
- Dragging a point moves it **exactly as far as the mouse**; it no longer runs off at the edges.

## Modelling

- **New: Urchin.** Add ▸ Branch ▸ Urchin spreads spikes over a ball, with Count, **Start, End**, Radius and Height.
  - Curves run from Start to End, so a bell curve makes the middle spikes longest.
  - Radius has its own curve to shape the ball.
- **Fold** (Spine ▸ Orientation): children on opposite sides of the parent tilt like mirror images, making **V** or **A** shapes.
- **Children start level.** They come out sideways and lined up on every parent, no longer randomly turned. Rotation and Roll turn them from there.
- **Spread** fans the children of a step, or of an Interval group, evenly apart along the parent.
- **Clip** (Generation ▸ Boundaries) is now a spacing. Instances of a node closer than Clip to one already kept are removed.
- **Knockout** works: it removes crowded branches and leaves.
- **Match one V tile** works: each branch is exactly one bark repeat long.
- **Break seed** works: a seed always breaks the same branches, and a new seed breaks others.
- **Spine only** branches show as lines while their node is selected. **Show ▸ Splines** shows every branch's spine.
- **Segments:** the spine is shaped with as many points as the branch's **length segments**; the old Accuracy setting is gone.
- **Start angle** on trunks follows its curve once you draw one.
- **Rotation** and **Sink** have curves.
- **Variance** has 7 spread modes: Uniform, Gaussian, Favor high, Favor low, Extremes, Either end, Steps.

## Skin and surface

- **Welding:** Upper scale and Lower scale now shape the two sides of the joint separately.
- **Flares** are real root buttresses: separate lobes, each with its own angle, size and height. They get extra detail and smooth shading.
- **Bifurcation** forks start as thick as the parent, so the two arms blend into one Y.
- **Smoother shading** on the trunk and with displacement.

## UVs

- The **UV Mapping settings work**: U wraps and offset, V style, anchor, scale and offset.
- **New Bend group:** Tilt skews the picture and Twist turns it along the branch.
- **Tiling ▸ Areas** (was "0-1 patches") maps branches into a material's **UV areas**:
  - Pick one area, or **All** so each branch takes one.
  - Fit with **V tiling, U tiling or UV fixed**.
- **UV viewer:** pan, zoom and a **Fit** button. It outlines the material's areas and updates as you change settings.

## Fronds

- **Source:** **Card** (a plain card, full width end to end, shaped only by the Width curve), **Mesh** (a mesh from your list) or **Material** (the material's own cutout meshes).
  - The Mesh list is greyed out unless Source is Mesh.
  - Fronds in older files that use a mesh keep using it.
- **Material** is the first setting (was "Frond"). The unused Tint is gone.
- **Fold** folds the card into a V or A. **Twist** (was Curl) twists it toward the tip. **Roll** rolls the whole card.
- **Width segments** can go down to 1, a flat card.
- **Length segments** match the stem the frond grows on, or set them yourself in Segments ▸ Length.

## Viewport

- **Render modes:** Material, Solid (flat colours), AO (white, with cutouts and occlusion) and Normal. **Wireframe** is a checkbox that draws black lines over any mode. Orthographic stays.
- **Background** (Preferences ▸ View): Sky, Grey or Dark.
- **Mouse-wheel scrolling** keeps working after you type a value into a field.
- A **graph with many points** no longer lags while you drag. The tree updates up to 10 times a second during a drag and fully when you let go.

## Files and presets

- **File ▸ Open recent** lists your last files.
- **Your Broadleaf** (from the Presets folder) is now the tree TreeCraft starts with.
- Startup files and samples live in **`library/startup`** and **`library/samples`** beside TreeCraft, ready to edit.
- Paths in the Output and Preferences are shown **short** (`./library`), so your own folder names stay private.
