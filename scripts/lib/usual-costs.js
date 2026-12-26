// WHAT A PICTURE USUALLY COSTS, out of the game's cost file (debug/frame_costs.json; 2026-12-25). The averages in it follow the last six
// or seven pictures, and a rig reads them in the moment its own screenshot is saved, so that one slow picture is in them. `usual` holds the
// same ids over the last 120 without the slowest and the fastest tenth (crates/humanity-core/src/frame_costs/usual.rs). This puts
// those where every reader looks. A file from an older build, or one written before a second or two had passed, is given back as it is.
const LEAST = 60;

function usualCosts(costs) {
  const u = costs && costs.usual;
  if (!u || !(u.pictures >= LEAST)) return costs;
  return { ...costs, frame_ms: u.frame_ms, cpu_ms: u.cpu_ms, thread_ms: u.thread_ms, gpu_ms: u.gpu_ms };
}

module.exports = { usualCosts, LEAST };
