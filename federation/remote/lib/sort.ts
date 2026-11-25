/**
 * The API sorts by one field (`?sort=-received_date`); `DataTable` keeps a list of sorted columns.
 * These keep it to the one column clicked last. `fields` maps a column id to the API's field.
 */
import type { SortItem } from "@zerpto/ui";

/** The header's state for a `?sort=` value; nothing for the default, so it shows unsorted. */
export function sortItems(
  sort: string,
  fallback: string,
  fields: Record<string, string>,
): SortItem[] {
  if (sort === fallback) return [];
  const field = sort.replace(/^-/, "");
  const id = Object.keys(fields).find((column) => fields[column] === field);
  return id ? [{ id, direction: sort.startsWith("-") ? "desc" : "asc" }] : [];
}

/** The new header state and `?sort=` value after a header click. */
export function sortParam(
  current: SortItem[],
  next: SortItem[],
  fallback: string,
  fields: Record<string, string>,
) {
  const changed = next.find(
    (item) => !current.some((old) => old.id === item.id && old.direction === item.direction),
  );
  if (!changed) return { items: [], sort: fallback };
  const field = fields[changed.id];
  return { items: [changed], sort: changed.direction === "desc" ? `-${field}` : field };
}
