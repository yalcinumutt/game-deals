const usd = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD" });
export const money = (n: number) => (n === 0 ? "Free" : usd.format(n));

const date = new Intl.DateTimeFormat("en-US", { year: "numeric", month: "short", day: "numeric" });
export const day = (unixSeconds: number) => date.format(new Date(unixSeconds * 1000));

export const percent = (n: number) => `-${Math.round(n)}%`;

/** Search params are JSON-parsed by the router, so "1" arrives as a number. */
export function asNumber(value: unknown): number | undefined {
  const n = typeof value === "number" ? value : Number(value);
  return value !== undefined && value !== "" && Number.isFinite(n) ? n : undefined;
}
