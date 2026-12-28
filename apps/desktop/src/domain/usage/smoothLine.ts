export type LinePoint = { x: number; y: number };

/**
 * Path of a smooth line through the points, from the left to the right. It never goes above or
 * below two neighbours, so that a day without use does not look like less than zero.
 */
export function smoothLine(points: LinePoint[]): string {
  const [first, ...others] = points;
  if (!first) {
    return "";
  }
  const slopes = points.slice(1).map((own, place) => {
    const before = points[place] ?? own;
    return (own.y - before.y) / (own.x - before.x);
  });
  const lean = points.map((_, place) => {
    const before = slopes[place - 1];
    const after = slopes[place];
    if (before === undefined || after === undefined) {
      return before ?? after ?? 0;
    }
    return before * after <= 0 ? 0 : (2 * before * after) / (before + after);
  });
  let path = `M${round(first.x)} ${round(first.y)}`;
  others.forEach((own, place) => {
    const before = points[place] ?? own;
    const third = (own.x - before.x) / 3;
    const leave = before.y + third * (lean[place] ?? 0);
    const arrive = own.y - third * (lean[place + 1] ?? 0);
    path += `C${round(before.x + third)} ${round(leave)} ${round(own.x - third)} ${round(arrive)} ${round(own.x)} ${round(own.y)}`;
  });
  return path;
}

function round(value: number): number {
  return Math.round(value * 1_000) / 1_000;
}
