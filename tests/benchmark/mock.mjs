function medianDelta(runs, metric) {
  const changes = [];
  for (let i = 0; i < 6; i += 2) {
    const pair = runs.slice(i, i + 2);
    const a = metric(pair.find((r) => r.side === "A"));
    const b = metric(pair.find((r) => r.side === "B"));
    changes.push((100 * (b - a)) / a);
  }
  return changes.sort((a, b) => a - b)[1];
}

function preview(input) {
  if (input?.kind === "legacy")
    return {
      clientFps: input.runs.map((r) => r.clientFps),
      over50: input.runs.map((r) => r.over50),
      reason: "preview",
      canApply: false,
    };
  if (
    input?.kind === "preflight" &&
    input.a.compact !== input.b.compact &&
    input.a.xmxMiB !== input.b.xmxMiB
  )
    return { reason: "multipleChanges", canApply: false };
  if (input?.kind === "confirmation" && input.runs.length === 6) {
    const fps = medianDelta(input.runs, (r) => r.loops / r.durationMs);
    const ram = medianDelta(input.runs, (r) => r.workingSetBytes);
    const p99 = medianDelta(input.runs, (r) => r.p99Ns);
    if (fps < -3)
      return {
        reason: "fpsLoss",
        medianFpsPercent: Math.round(fps),
        medianRamPercent: ram,
        canApply: false,
      };
    if (
      input.goal === "stutter" &&
      p99 <= -10 &&
      ram <= 5 &&
      input.runs.every((r) => !r.suspicious && r.over50 === 0)
    )
      return {
        reason: "recommend",
        medianP99Percent: p99,
        canApply: true,
        saved: false,
      };
  }
  return { canApply: false };
}

export function mockComparison(
  scenario,
  disk = { settings: { adaptive: true } },
) {
  const input = structuredClone(scenario);
  let state = preview(input);
  return async (op, args = {}) => {
    switch (op) {
      case "benchmarkStatus":
        return structuredClone(state);
      case "benchmarkCancel":
        state = { canApply: false, reason: "cancel" };
        return;
      case "benchmarkFail": {
        if (!input.faults.includes(args.fault)) throw Error("fault");
        state = {
          reason: args.fault,
          canApply: false,
          ...(input.kind === "capture"
            ? { retry: "pair", reuse: false }
            : {
                worldChanged: false,
                gcChanged: false,
                settingsChanged: false,
              }),
        };
        return structuredClone(state);
      }
      case "benchmarkApply": {
        if (!state.canApply || (disk.settings.adaptive && !args.manual))
          throw Error("blocked");
        disk.previous = structuredClone(disk.settings);
        disk.settings = {
          ...disk.settings,
          adaptive: false,
          compact: input.b.compact,
          ram: input.b.xmxMiB,
        };
        state = { saved: true, canApply: false };
        return;
      }
      case "benchmarkUndo": {
        if (!disk.previous) throw Error("missing");
        disk.settings = disk.previous;
        delete disk.previous;
        state = { canApply: false, restored: disk.settings };
        return structuredClone(state);
      }
      default:
        throw Error("operation");
    }
  };
}
