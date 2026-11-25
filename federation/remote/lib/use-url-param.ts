import { useUrlParam as useKitUrlParam } from "@zerpto/ui/extension-kit";
import { useHost } from "../host";

/** The kit's `useUrlParam`, fed with this page's address from the host. */
export function useUrlParam<T extends string>(
  key: string,
  fallback: NoInfer<T>,
  allowed: readonly T[],
): [T, (value: T) => void] {
  const { path, search, navigate } = useHost();
  return useKitUrlParam<T>({ path, search, navigate }, key, fallback, allowed);
}
