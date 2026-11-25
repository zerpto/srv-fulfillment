/**
 * Quantities as decimal strings, worked as scaled integers so no float is ever involved. The API
 * sends and takes strings such as `"60.00"`; people may type `60`, `60.5` or `60,5`.
 */

/** Fraction digits kept when working with quantities. */
const SCALE = 4;
const FACTOR = 10n ** BigInt(SCALE);
const DECIMAL = /^\d+(\.\d+)?$/;

/**
 * `"12.5"` is `125000n` (scaled by 10^4); `null` when the text is not a non-negative decimal or
 * has more than four fraction digits that are not zero. A comma is read as the decimal point.
 */
export function parseQuantity(text: string | null | undefined): bigint | null {
  const value = (text ?? "").trim().replace(",", ".");
  if (!DECIMAL.test(value)) return null;
  const [whole, raw = ""] = value.split(".");
  const fraction = raw.replace(/0+$/, "");
  if (fraction.length > SCALE) return null;
  return BigInt(whole) * FACTOR + BigInt(fraction.padEnd(SCALE, "0"));
}

/** `125000n` is `"12.5"`: the shortest form, which is what the API is sent. */
export function quantityText(value: bigint): string {
  const negative = value < 0n;
  const abs = negative ? -value : value;
  const whole = abs / FACTOR;
  const fraction = (abs % FACTOR).toString().padStart(SCALE, "0").replace(/0+$/, "");
  return `${negative ? "-" : ""}${whole}${fraction ? `.${fraction}` : ""}`;
}

/** What is still open on an order line: ordered minus done, never below zero. */
export function remaining(ordered: string, done: string | null | undefined): bigint {
  const left = (parseQuantity(ordered) ?? 0n) - (parseQuantity(done) ?? 0n);
  return left > 0n ? left : 0n;
}

/** The sum of the quantities; ones that do not parse count as zero. */
export function sumQuantities(values: string[]): bigint {
  return values.reduce((sum, value) => sum + (parseQuantity(value) ?? 0n), 0n);
}

/** A quantity as people read it: `1,234.5` (`en`) or `1.234,5` (`id`). */
export function formatQuantity(value: string | bigint, locale: "en" | "id"): string {
  const parsed = typeof value === "bigint" ? value : parseQuantity(value);
  if (parsed === null) return String(value);
  const [whole, fraction] = quantityText(parsed).split(".");
  const [group, point] = locale === "id" ? [".", ","] : [",", "."];
  const grouped = whole.replace(/\B(?=(\d{3})+(?!\d))/g, group);
  return fraction ? `${grouped}${point}${fraction}` : grouped;
}

/**
 * The part of an order line's amount that belongs to `quantity`: `amount` is for all of `ordered`.
 * Rounded half up at four decimals, as the service prices a receipt. Scaled as `parseQuantity`
 * scales; `null` when a figure is missing.
 */
export function proportion(
  amount: string | null | undefined,
  quantity: bigint,
  ordered: string,
): bigint | null {
  const total = parseQuantity(amount);
  const of = parseQuantity(ordered);
  if (total === null || of === null || of === 0n) return null;
  return (total * quantity + of / 2n) / of;
}

/** A scaled amount as people read it, in cents at most: `1,234` or `1,234.50`. */
export function formatAmount(value: bigint, locale: "en" | "id"): string {
  const cents = (value + FACTOR / 200n) / (FACTOR / 100n);
  const whole = formatQuantity((cents / 100n) * FACTOR, locale);
  const rest = (cents % 100n).toString().padStart(2, "0");
  return rest === "00" ? whole : `${whole}${locale === "id" ? "," : "."}${rest}`;
}

/**
 * `"1234567.5"` with two decimals and the currency code: `IDR 1,234,567.50`. For order totals,
 * shown beside an order; never computed here.
 */
export function formatMoney(text: string, currency: string, locale: "en" | "id"): string {
  const match = /^(-?)(\d+)(?:\.(\d+))?$/.exec(text.trim());
  if (!match) return `${currency} ${text}`;
  const [group, point] = locale === "id" ? [".", ","] : [",", "."];
  const grouped = match[2].replace(/\B(?=(\d{3})+(?!\d))/g, group);
  const fraction = (match[3] ?? "").padEnd(2, "0").slice(0, 2);
  return `${currency} ${match[1]}${grouped}${point}${fraction}`;
}
