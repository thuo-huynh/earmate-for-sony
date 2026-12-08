// Drawing the equalizer: six values from -10 to 10 as a smooth curve.

export const clampBand = (v: number) => Math.max(-10, Math.min(10, Math.round(v)));

/** Y position of a band value in a box `height` tall: +10 at the top, -10 at the bottom. */
export function bandY(value: number, height: number) {
  const pad = 10;
  return pad + ((10 - clampBand(value)) / 20) * (height - 2 * pad);
}

/** The curve through `bands`, spread evenly across `width`, plus the area under it. */
export function curve(bands: readonly number[], width: number, height: number) {
  const points = bands.map((v, i) => ({ x: (width * (i + 0.5)) / bands.length, y: bandY(v, height) }));
  let line = `M${points[0].x} ${points[0].y}`;
  for (let i = 1; i < points.length; i++) {
    const a = points[i - 1];
    const b = points[i];
    const mx = (a.x + b.x) / 2;
    line += ` C${mx} ${a.y} ${mx} ${b.y} ${b.x} ${b.y}`;
  }
  const last = points[points.length - 1];
  const area = `${line} L${last.x} ${height} L${points[0].x} ${height} Z`;
  return { line, area, points };
}
