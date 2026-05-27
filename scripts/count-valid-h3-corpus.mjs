#!/usr/bin/env node

const MAX_RESOLUTION = 15;
const MAX_BASE_CELL = 121;
const PENTAGON_BASE_CELLS = new Set([4, 14, 24, 38, 49, 58, 63, 72, 83, 97, 107, 117]);

function usage() {
  console.error(
    [
      "Usage: node scripts/count-valid-h3-corpus.mjs [--max-resolution <N>] [--exact]",
      "",
      "Computes bit-layout-valid H3 Cell index counts.",
      "Without --exact, prints counts for each resolution plus the cumulative 0..N total.",
      "Default N is 15.",
    ].join("\n"),
  );
}

function parseArgs(argv) {
  let maxResolution = 15;
  let exact = false;
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--max-resolution") {
      maxResolution = parseResolution(argv[++i]);
    } else if (argv[i] === "--exact") {
      exact = true;
    } else {
      throw new Error(`unexpected argument: ${argv[i]}`);
    }
  }
  return { maxResolution, exact };
}

function parseResolution(value) {
  if (!/^\d+$/.test(value ?? "")) {
    throw new Error("resolution must be an integer");
  }
  const parsed = Number(value);
  if (!Number.isSafeInteger(parsed) || parsed < 0 || parsed > MAX_RESOLUTION) {
    throw new Error(`resolution must be in 0..${MAX_RESOLUTION}`);
  }
  return parsed;
}

function countValidCellsThroughResolution(maxResolution) {
  let total = 0n;
  for (let res = 0; res <= maxResolution; res += 1) {
    total += countValidCellsAtResolution(res);
  }
  return total;
}

function countValidCellsAtResolution(res) {
  let total = 0n;
  for (let base = 0; base <= MAX_BASE_CELL; base += 1) {
    total += countValidDigits(BigInt(res), PENTAGON_BASE_CELLS.has(base), false);
  }
  return total;
}

function countValidDigits(remaining, pentagonBranch, leftPentagonBranch) {
  if (remaining === 0n) {
    return 1n;
  }
  if (!pentagonBranch || leftPentagonBranch) {
    return 7n ** remaining;
  }

  const center = countValidDigits(remaining - 1n, true, false);
  const allowedNonCenter = 5n * countValidDigits(remaining - 1n, true, true);
  return center + allowedNonCenter;
}

try {
  const { maxResolution, exact } = parseArgs(process.argv.slice(2));
  if (exact) {
    console.log(`valid H3 cells at resolution ${maxResolution}: ${countValidCellsAtResolution(maxResolution).toString()}`);
  } else {
    for (let res = 0; res <= maxResolution; res += 1) {
      console.log(`resolution ${res}: ${countValidCellsAtResolution(res).toString()}`);
    }
    console.log(`total 0..${maxResolution}: ${countValidCellsThroughResolution(maxResolution).toString()}`);
  }
} catch (err) {
  usage();
  console.error(`\n${err.message}`);
  process.exit(1);
}
