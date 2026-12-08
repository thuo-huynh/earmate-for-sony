import { curve, bandY } from "./eq";

test("a flat curve sits on the middle line", () => {
  const ys = [0, 0, 0, 0, 0, 0].map((v) => bandY(v, 140));
  expect(new Set(ys)).toEqual(new Set([70]));
});

test("bands are clamped to -10..10 and fill the height", () => {
  expect(bandY(10, 140)).toBeLessThan(bandY(-10, 140));
  expect(bandY(25, 140)).toBe(bandY(10, 140));
  expect(bandY(-25, 140)).toBe(bandY(-10, 140));
});

test("the curve passes through every band and closes for the fill", () => {
  const { line, area, points } = curve([0, 2, 4, 6, 8, 10], 600, 140);
  expect(points).toHaveLength(6);
  expect(points[0].x).toBe(50);
  expect(points[5].x).toBe(550);
  expect(line.startsWith("M50 ")).toBe(true);
  expect(area.endsWith("Z")).toBe(true);
});
