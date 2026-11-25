/** Small pieces the line tables of the documents share. */
import { SearchField, type TableList } from "@zerpto/ui";
import clsx from "clsx";

/** All the rows are loaded with the document: nothing pending, no further pages. */
export function staticList<T>(rows: T[]): TableList<T> {
  return {
    rows,
    isPending: false,
    isError: false,
    error: null,
    refetch: () => {},
    hasNextPage: false,
    isFetchingNextPage: false,
    fetchNextPage: () => {},
  };
}

/**
 * The body of a card that holds a table: the table's cells take the card's inset, and a frozen
 * first column sticks at the card's edge (the card does not run under the sidebar).
 */
export const TABLE_BODY = "[--gutter:1.25rem] [--row-start:1.25rem] [--shell-rail:0px]";

/** True when one of `texts` contains `query` (any case). An empty query matches everything. */
export function matchesQuery(query: string, ...texts: (string | null | undefined)[]) {
  const wanted = query.trim().toLocaleLowerCase();
  return !wanted || texts.some((text) => text?.toLocaleLowerCase().includes(wanted));
}

/** An item on one line: its number on the document, its name, and its code until `xl`. */
export function ItemCell({ no, name, code }: { no?: number; name: string; code?: string }) {
  return (
    <span
      className="flex max-w-[26rem] min-w-0 items-baseline gap-2"
      title={code ? `${name} · ${code}` : name}
    >
      {no !== undefined && <span className="w-6 shrink-0 text-zinc-400 tabular-nums">{no}</span>}
      <span className="truncate font-medium text-zinc-900 dark:text-white">{name}</span>
      {code && (
        <span
          className={clsx(
            "shrink-0 font-mono text-[11px] text-zinc-500 xl:hidden dark:text-zinc-400",
          )}
        >
          {code}
        </span>
      )}
    </span>
  );
}

/** The search bar above several tables that share one search. */
export function TableSearchBar({
  value,
  onChange,
  placeholder,
}: {
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
}) {
  return (
    <div className="border-b border-zinc-200 py-2.5 pr-(--gutter) pl-(--row-start) dark:border-white/10">
      <SearchField
        value={value}
        onChange={onChange}
        placeholder={placeholder}
        label={placeholder}
      />
    </div>
  );
}
