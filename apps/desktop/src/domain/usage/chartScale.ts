const STEPS = [1, 2, 2.5, 5, 10];

/** Round marks from zero until something above the largest value. */
export function marksUntil(largest: number, parts = 3): number[] {
  if (!(largest > 0)) {
    return [0, 1];
  }
  const wanted = largest / parts;
  const size = 10 ** Math.floor(Math.log10(wanted));
  const step = (STEPS.find((own) => own * size >= wanted) ?? 10) * size;
  const count = Math.ceil(largest / step);
  // Multiplying, and not adding, keeps 0.3 from being 0.30000000000000004.
  return Array.from({ length: count + 1 }, (_, place) => Number((place * step).toPrecision(12)));
}
