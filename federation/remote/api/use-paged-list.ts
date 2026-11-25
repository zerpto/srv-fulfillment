import { useCallback, useEffect, useRef, useState } from "react";
import type { ApiError, ApiResult, Listed } from "./result";
import type { Pagination } from "./types";

const PER_PAGE = 25;

type Loaded<T> = {
  /** What was asked, so an answer to an older question is never shown. */
  id: string;
  rows: T[];
  page: number;
  totalPages: number;
  error: ApiError | null;
};

type LoadPage<T> = (
  page: number,
  perPage: number,
  signal?: AbortSignal,
) => Promise<ApiResult<Listed<T, { pagination: Pagination }>>>;

/**
 * One page at a time ("load more"): `rows` is every loaded page. Shaped as `TableList` for
 * `DataTable`. Reloads from page 1 when `key` changes (the filters) or after `refetch`. `onRows`
 * sees every row loaded, for a cache.
 */
export function usePagedList<T extends { id: string }>(
  load: LoadPage<T>,
  key: string,
  onRows?: (rows: T[]) => void,
) {
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<Loaded<T> | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const id = `${key}#${attempt}`;
  const currentId = useRef(id);
  currentId.current = id;
  const loadRef = useRef(load);
  loadRef.current = load;
  const onRowsRef = useRef(onRows);
  onRowsRef.current = onRows;

  useEffect(() => {
    const controller = new AbortController();
    loadRef.current(1, PER_PAGE, controller.signal).then((result) => {
      if (controller.signal.aborted) return;
      setLoadingMore(false);
      if (result.ok) onRowsRef.current?.(result.data.data);
      setLoaded(
        result.ok
          ? {
              id,
              rows: result.data.data,
              page: 1,
              totalPages: result.data.meta.pagination.total_pages,
              error: null,
            }
          : { id, rows: [], page: 1, totalPages: 1, error: result },
      );
    });
    return () => controller.abort();
  }, [id]);

  const current = loaded?.id === id ? loaded : null;
  const hasNextPage =
    current !== null && current.error === null && current.page < current.totalPages;

  const fetchNextPage = useCallback(async () => {
    if (!current || loadingMore) return;
    setLoadingMore(true);
    const result = await loadRef.current(current.page + 1, PER_PAGE);
    // The filter changed meanwhile: this page belongs to another list.
    if (currentId.current !== id) return;
    setLoadingMore(false);
    if (!result.ok) return;
    onRowsRef.current?.(result.data.data);
    const known = new Set(current.rows.map((row) => row.id));
    setLoaded({
      ...current,
      rows: [...current.rows, ...result.data.data.filter((row) => !known.has(row.id))],
      page: current.page + 1,
      totalPages: result.data.meta.pagination.total_pages,
    });
  }, [current, id, loadingMore]);

  return {
    rows: current?.rows ?? [],
    isPending: current === null,
    isError: current?.error != null,
    error: current?.error ?? null,
    refetch: () => setAttempt((count) => count + 1),
    hasNextPage,
    isFetchingNextPage: loadingMore,
    fetchNextPage,
  };
}
