import { describe, expect, test } from "bun:test";

import { share } from "../partition.ts";

const named = (name: string) => name;

describe("share", () => {
  test("gives every item to exactly one leg", () => {
    const items = ["e", "a", "d", "b", "c", "f", "g"];
    const legs = [1, 2, 3].map((leg) => share(items, named, leg, 3));
    expect(legs.flat().toSorted()).toEqual(items.toSorted());
    expect(legs).toEqual([
      ["a", "d", "g"],
      ["b", "e"],
      ["c", "f"],
    ]);
  });

  test("does not depend on the order it is given", () => {
    expect(share(["b", "a", "c"], named, 1, 2)).toEqual(share(["c", "b", "a"], named, 1, 2));
  });

  test("leaves a leg empty when there are fewer items than legs", () => {
    expect(share(["a"], named, 2, 4)).toEqual([]);
  });
});
