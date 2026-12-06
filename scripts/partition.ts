import { readFileSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

interface Description {
  name: string;
  scripts?: { test?: string };
}

interface Member {
  name: string;
  targets: { crate_types: string[] }[];
}

const root = realpathSync(join(import.meta.dir, ".."));
const oneTestAtATime = /^cargo test --package (\S+) -- --test-threads=1$/;
const flagSeparator = "\u001f";

export function share<T>(items: readonly T[], key: (item: T) => string, leg: number, legs: number) {
  return items
    .toSorted((first, second) => key(first).localeCompare(key(second)))
    .filter((_, index) => index % legs === leg - 1);
}

function fail(reason: string): never {
  console.error(`partition: ${reason}`);
  process.exit(1);
}

function read(command: string[]): string {
  const result = Bun.spawnSync(command, { cwd: root, stdout: "pipe", stderr: "inherit" });
  if (!result.success) {
    fail(`${command.join(" ")} failed`);
  }
  return result.stdout.toString();
}

function hasPassed(command: string[], folder = root, environment = process.env): boolean {
  return Bun.spawnSync(command, {
    cwd: folder,
    env: environment,
    stdout: "inherit",
    stderr: "inherit",
  }).success;
}

function described(folder: string): Description {
  return JSON.parse(readFileSync(join(root, folder, "package.json"), "utf8")) as Description;
}

function withoutThePathsOfThisMachine(): string {
  const cargoHome = process.env.CARGO_HOME ?? join(homedir(), ".cargo");
  const sysroot = read([process.env.RUSTC ?? "rustc", "--print", "sysroot"]).trim();
  return [
    [cargoHome, "/cargo"],
    [sysroot, "/rust"],
    [root, "/blossom"],
  ]
    .map(([path, written]) => `--remap-path-prefix=${path}=${written}`)
    .join(flagSeparator);
}

function buildTheModules(): void {
  const metadata = JSON.parse(
    read(["cargo", "metadata", "--no-deps", "--format-version", "1"]),
  ) as {
    packages: Member[];
  };
  const modules = metadata.packages.filter((member) =>
    member.targets.some((target) => target.crate_types.includes("cdylib")),
  );
  const isBuilt = hasPassed(
    [
      "cargo",
      "build",
      "--target",
      "wasm32-unknown-unknown",
      "--profile",
      "release",
      "--target-dir",
      join(root, "target"),
      ...modules.flatMap((member) => ["--package", member.name]),
    ],
    root,
    { ...process.env, CARGO_ENCODED_RUSTFLAGS: withoutThePathsOfThisMachine() },
  );
  if (!isBuilt) {
    fail("the modules of the plugins did not build");
  }
}

if (import.meta.main) {
  const [leg, legs, ...folders] = process.argv.slice(2);
  const index = Number(leg);
  const count = Number(legs);
  if (!Number.isInteger(index) || !Number.isInteger(count) || index < 1 || index > count) {
    fail("usage: bun partition.ts <leg> <legs> <folder>...");
  }
  const packages: string[] = [];
  const filters: string[] = [];
  const wholes: string[] = [];
  for (const folder of folders) {
    const { name, scripts } = described(folder);
    const cargo = scripts?.test?.match(oneTestAtATime)?.[1];
    if (cargo) {
      packages.push(cargo);
      filters.push(`--filter=${name}^...`);
    } else if (scripts?.test) {
      wholes.push(folder);
    }
  }
  const chosen = share(wholes, (folder) => folder, index, count);
  filters.push(...chosen.map((folder) => `--filter=${described(folder).name}`));
  if (filters.length > 0) {
    read(["bunx", "turbo", "run", "build", "--output-logs=errors-only", ...filters]);
  }
  let isGreen = true;
  for (const folder of chosen) {
    console.log(`partition ${index}/${count}: ${folder}`);
    isGreen = hasPassed(["bun", "run", "test"], join(root, folder)) && isGreen;
  }
  if (packages.length > 0) {
    buildTheModules();
    isGreen =
      hasPassed([
        "cargo",
        "nextest",
        "run",
        "--config-file",
        join(import.meta.dir, "nextest.toml"),
        "--profile",
        "ci",
        "--partition",
        `count:${index}/${count}`,
        ...packages.flatMap((name) => ["--package", name]),
      ]) && isGreen;
  }
  process.exit(isGreen ? 0 : 1);
}
