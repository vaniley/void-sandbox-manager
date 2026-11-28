import assert from "node:assert/strict";
import test from "node:test";
import { selectProfiles } from "../src/model.ts";
import type { Profile } from "../src/model.ts";

const fixture: Profile[] = [
  { id: "a", name: "A work profile", description: "Pen tests", engine: "chromium", state: "stopped", archived: false, last_launch: null, last_error: null },
  { id: "b", name: "B personal", description: "", engine: "firefox", state: "running", archived: false, last_launch: 42, last_error: null },
  { id: "c", name: "C old work", description: "", engine: "firefox", state: "stopped", archived: true, last_launch: 100, last_error: null },
];

test("uses actual runtime status and keeps the archive in its own view", () => {
  assert.deepEqual(selectProfiles(fixture, "running", "", "name").map((p) => p.id), ["b"]);
  assert.deepEqual(selectProfiles(fixture, "archived", "work", "name").map((p) => p.id), ["c"]);
});

test("finds descriptions and engines, sorts by last launch, and preserves the source", () => {
  assert.deepEqual(selectProfiles(fixture, "current", " PEN ", "name").map((p) => p.id), ["a"]);
  assert.deepEqual(selectProfiles(fixture, "current", "firefox", "name").map((p) => p.id), ["b"]);
  assert.deepEqual(selectProfiles(fixture, "current", "", "recent").map((p) => p.id), ["b", "a"]);
  assert.deepEqual(fixture.map((p) => p.id), ["a", "b", "c"]);
});
