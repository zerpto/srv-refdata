import { MapIcon } from "@heroicons/react/24/outline";
import { EmptyState, PageHeader, Section } from "@zerpto/ui";
import type { PageProps } from "./page-props";

/** Placeholder until the service has screens. */
export function OverviewPage({ t }: PageProps) {
  return (
    <>
      <PageHeader title={t.title} description={t.description} />
      <Section>
        <EmptyState icon={MapIcon} title={t.emptyTitle} description={t.emptyBody} />
      </Section>
    </>
  );
}
