import { spawnSync } from "node:child_process";
import { copyFileSync, renameSync, rmSync } from "node:fs";
import { randomUUID } from "node:crypto";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";
const root = fileURLToPath(new URL("../", import.meta.url));
const cli = path.join(
  path.dirname(
    createRequire(import.meta.url).resolve("@tauri-apps/cli/package.json"),
  ),
  "tauri.js",
);
const args = process.argv.slice(2);
const env = { ...process.env };
if (args[0] === "build" && process.platform === "win32") {
  // Prevent native diagnostics from disclosing the builder's home or checkout path.
  const flags =
    env.CARGO_ENCODED_RUSTFLAGS?.split("\x1f") ??
    env.RUSTFLAGS?.split(/\s+/) ??
    [];
  for (const [dir, alias] of [
    [env.USERPROFILE, "/builder"],
    [env.CARGO_HOME, "/cargo"],
    [path.resolve(root), "/src"],
  ]) {
    if (dir) flags.push("--remap-path-prefix=" + dir + "=" + alias);
  }
  env.CARGO_ENCODED_RUSTFLAGS = flags.join("\x1f");
}
const result = spawnSync(process.execPath, [cli, ...args], {
  stdio: "inherit",
  cwd: root,
  env,
});
if (result.status !== 0) process.exit(result.status ?? 1);
if (
  process.platform === "win32" &&
  args[0] === "build" &&
  !args.some(
    (a) =>
      ["--debug", "-d", "--help", "-h", "--version", "-V"].includes(a) ||
      a.startsWith("--target") ||
      a === "-t",
  )
) {
  if (process.env.TORBOX_SIGN_RELEASE === "1") {
    if (args.includes("--no-bundle"))
      throw new Error("A signed release needs both artifacts.");
    const steps = [
      ["powershell.exe", ["-NoProfile", "-File", "scripts/sign-update.ps1"]],
      [
        "cargo",
        [
          "run",
          "--locked",
          "--manifest-path",
          "src-tauri/Cargo.toml",
          "--example",
          "prepare_release",
        ],
      ],
    ];
    for (const [program, params] of steps) {
      const step = spawnSync(program, params, {
        cwd: root,
        stdio: "inherit",
        windowsHide: true,
      });
      if (step.error) throw step.error;
      if (step.status !== 0) process.exit(step.status ?? 1);
    }
  }
  const dest = path.join(root, "TorBox Desktop.exe"),
    tmp = dest + "." + randomUUID() + ".tmp";
  try {
    copyFileSync(
      path.join(root, "src-tauri", "target", "release", "torbox-desktop.exe"),
      tmp,
    );
    renameSync(tmp, dest);
    console.log("Updated " + dest);
  } catch (e) {
    console.error(
      "Root EXE update failed (" +
        e.code +
        "). Quit TorBox Desktop from the tray and rerun the build.",
    );
    process.exitCode = 1;
  } finally {
    rmSync(tmp, { force: true });
  }
}
