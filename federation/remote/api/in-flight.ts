import type { ApiResult } from "./result";

const running = new Map<string, Promise<unknown>>();

/**
 * One request for everyone asking for `key` at the same time (a page's flow bar and its header
 * read the same things). Nothing is kept once it has answered.
 */
export function shared<T>(key: string, run: () => Promise<ApiResult<T>>): Promise<ApiResult<T>> {
  let pending = running.get(key) as Promise<ApiResult<T>> | undefined;
  if (!pending) {
    pending = run().finally(() => running.delete(key));
    running.set(key, pending);
  }
  return pending;
}
