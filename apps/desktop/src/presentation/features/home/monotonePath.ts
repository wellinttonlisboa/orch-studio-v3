type Point = { x: number; y: number };

function slope(left: Point, right: Point): number {
  const run = right.x - left.x;
  return run === 0 ? 0 : (right.y - left.y) / run;
}

/** Tangents that keep a cumulative line from dipping between hours. */
function tangents(points: Point[]): number[] {
  const last = points.length - 1;
  const delta = points
    .slice(0, last)
    .map((point, index) => slope(point, points[index + 1] ?? point));
  const tangent = points.map((_, index) => {
    if (index === 0) {
      return delta[0] ?? 0;
    }
    if (index === last) {
      return delta[last - 1] ?? 0;
    }
    const before = delta[index - 1] ?? 0;
    const after = delta[index] ?? 0;
    return before * after <= 0 ? 0 : (before + after) / 2;
  });
  for (let index = 0; index < last; index += 1) {
    const step = delta[index] ?? 0;
    if (step === 0) {
      tangent[index] = 0;
      tangent[index + 1] = 0;
      continue;
    }
    const a = (tangent[index] ?? 0) / step;
    const b = (tangent[index + 1] ?? 0) / step;
    const size = a * a + b * b;
    if (size > 9) {
      const scale = 3 / Math.sqrt(size);
      tangent[index] = scale * a * step;
      tangent[index + 1] = scale * b * step;
    }
  }
  return tangent;
}

/** A smooth monotone curve through the points, as an SVG path. */
export function monotonePath(points: Point[]): string {
  const first = points[0];
  if (!first) {
    return "";
  }
  if (points.length === 1) {
    return `M${first.x.toFixed(2)},${first.y.toFixed(2)}`;
  }
  const tangent = tangents(points);
  let path = `M${first.x.toFixed(2)},${first.y.toFixed(2)}`;
  for (let index = 0; index < points.length - 1; index += 1) {
    const left = points[index];
    const right = points[index + 1];
    if (!left || !right) {
      continue;
    }
    const run = (right.x - left.x) / 3;
    const c1x = left.x + run;
    const c1y = left.y + (tangent[index] ?? 0) * run;
    const c2x = right.x - run;
    const c2y = right.y - (tangent[index + 1] ?? 0) * run;
    path += `C${c1x.toFixed(2)},${c1y.toFixed(2)} ${c2x.toFixed(2)},${c2y.toFixed(2)} ${right.x.toFixed(2)},${right.y.toFixed(2)}`;
  }
  return path;
}
