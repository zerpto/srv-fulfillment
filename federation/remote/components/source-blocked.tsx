import { Alert, PageContainer, PageHeader, TextLink } from "@zerpto/ui";
import { useHost } from "../host";

/**
 * Shown instead of a new form whose source (`?order=`) cannot start it: unknown to this account,
 * not open, or nothing left. The order's own page belongs to another service, so the way out is
 * the list.
 */
export function SourceBlocked({
  title,
  message,
  href,
}: {
  title: string;
  message: string;
  /** The list to go back to. */
  href: string;
}) {
  const { t } = useHost();
  return (
    <PageContainer>
      <PageHeader title={title} />
      <Alert tone="info">{message}</Alert>
      <div className="mt-3">
        <TextLink href={href} variant="secondary">
          {t.common.back}
        </TextLink>
      </div>
    </PageContainer>
  );
}
