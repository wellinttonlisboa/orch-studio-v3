const WIDTH = 104;
const HEIGHT = 32;

/** The shape of some numbers, beside the one that says how much. */
export function Spark({ values }: { values: number[] }) {
  const top = Math.max(...values, 0);
  if (values.length < 2 || top === 0) {
    return null;
  }
  const points = values.map((own, place) => {
    const left = 1 + (place / (values.length - 1)) * (WIDTH - 2);
    return `${left.toFixed(1)},${(HEIGHT - 2 - (own / top) * (HEIGHT - 4)).toFixed(1)}`;
  });
  return (
    <svg
      width={WIDTH}
      height={HEIGHT}
      className="hidden shrink-0 text-accent-brand 2xl:block"
      aria-hidden="true"
    >
      <polyline
        points={points.join(" ")}
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinejoin="round"
        strokeLinecap="round"
      />
    </svg>
  );
}
