import { PageContainer, QueryError, Section } from "@zerpto/ui";

/** While a record loads. */
export function PageSkeleton() {
  return (
    <div aria-busy="true" className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5" />
  );
}

/** A failed load, with a retry (a `403` shows the host's "no access" instead). */
export function PageError({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  return (
    <PageContainer>
      <Section>
        <QueryError error={error} onRetry={onRetry} />
      </Section>
    </PageContainer>
  );
}

/** The user may not read this part of the extension. */
export function NoAccess() {
  return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
}
