# Renderer Architecture (Rust Engine, No Bevy)

> **Superseded (2026-12-11):** by [renderer-roadmap.md](../design/renderer-roadmap.md), which
> describes what the renderer has and lacks today and the order to build the rest, with the
> engine's rules in [docs/ai/renderer.md](../ai/renderer.md), the frame end to end in
> [render-frame.md](../design/render-frame.md) and the materials and pipelines in
> [materials-and-pipelines.md](../design/materials-and-pipelines.md). Kept as a record of the 2026-03 proposal (Vulkan
> first, a deferred and forward frame graph, five global quality tiers); as built, the game runs
> DirectX 12 on Windows (`src/renderer/gpu_choice.rs`) as a forward renderer with six shader class
> entries, temporal anti-aliasing (`src/renderer/taa.rs`) and quality chosen per control.

## Goals
- Highest practical fidelity with minimal install size.
- Scalable quality tiers from ultra-low to ultra.
- Deterministic simulation decoupled from render fidelity.

## Proposed Pipeline
- API backend: Vulkan (primary), DX12/Metal abstraction later.
- Frame graph renderer with explicit passes.
- Deferred+forward hybrid:
  - Deferred for opaque world geometry.
  - Forward for transparents, particles, UI overlays.
- Temporal upscaling + TAA/FSR-class upscaler.
- Clustered/forward+ lights for dense ship interiors.

## Material Strategy
- Procedural-first materials (noise/masks/parameterized shaders).
- Small texture atlases for essentials only.
- Triplanar/signed-distance detail to reduce UV dependence.

## World Integration
- Sector streaming (ship districts, transit shafts, public hubs).
- LOD + HLOD with smooth transitions.
- Occlusion culling and visibility cells for interior-heavy scenes.

## Quality Tiers
- Ultra Low: unlit/flat color, no post, tiny shadow budget.
- Low: basic PBR, single directional shadow cascade.
- Medium: full PBR, selective SSAO/bloom.
- High: advanced reflections/GI approximations.
- Ultra: max draw distance/effects within budget.

## Needs Decision
- Primary graphics API target for v1 (Vulkan-only vs multi-backend).
- Preferred antialiasing path (TAA-first or SMAA-first fallback).