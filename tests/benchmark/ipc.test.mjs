import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { mockComparison } from "./mock.mjs";

const suite = JSON.parse(
  readFileSync(new URL("./v1.json", import.meta.url), "utf8"),
);
const scenario = (id) => suite.cases.find((item) => item.id === id);
const start = (id) => mockComparison(scenario(id).input);

test("legacy capture stays read only", async () => {
  const ipc = start("A1");
  const summary = await ipc("benchmarkStatus");
  assert.deepEqual(summary, scenario("A1").expected);
  await assert.rejects(ipc("benchmarkApply", { canApply: true }));
});

test("reject two simultaneous changes", async () => {
  assert.deepEqual(
    await start("A2")("benchmarkStatus"),
    scenario("A2").expected,
  );
});

test("frozen configuration and explicit confirmation", async () => {
  for (const id of ["A3", "A4"]) {
    const ipc = start(id);
    const status = await ipc("benchmarkStatus");
    assert.deepEqual(status, scenario(id).expected);
    status.canApply = true;
    await assert.rejects(ipc("benchmarkApply", { manual: false }));
    if (id === "A4")
      await assert.rejects(ipc("benchmarkApply", { manual: true }));
    await ipc("benchmarkCancel");
    await assert.rejects(ipc("benchmarkApply", { manual: true }));
  }
});

test("no stale data on a failed pair or interruption", async () => {
  for (const id of ["A5", "A6"]) {
    const { input, expected } = scenario(id);
    for (const fault of input.faults) {
      const ipc = start(id);
      assert.deepEqual(await ipc("benchmarkFail", { fault }), {
        ...expected,
        reason: fault,
      });
      await assert.rejects(ipc("benchmarkApply", { manual: true }));
    }
  }
});

test("save and undo survive mock IPC restart", async () => {
  const { input, expected } = scenario("A7");
  const disk = { settings: structuredClone(input.before) };
  let ipc = mockComparison(scenario(input.source).input, disk);
  await ipc("benchmarkApply", { manual: true });
  assert.equal(disk.settings.adaptive, false);
  assert.equal(disk.settings.compact, true);
  ipc = mockComparison(null, disk);
  assert.deepEqual(await ipc("benchmarkUndo"), expected);
  assert.deepEqual(disk.settings, input.before);
  await assert.rejects(ipc("benchmarkUndo"));
});
