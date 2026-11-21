import type { ExtensionLocale } from "@zerpto/ui/extension";

const en = {
  title: "Reference data",
  description: "Regions, currencies and shared catalogues.",
  emptyTitle: "No screens yet",
  emptyBody: "Reference data screens will appear here.",
  back: "Back to reference data",
  notFoundTitle: "Page not found",
  notFoundBody: "This address doesn't match any page.",
};

export type Messages = typeof en;

const id: Messages = {
  title: "Data referensi",
  description: "Wilayah, mata uang, dan katalog bersama.",
  emptyTitle: "Belum ada halaman",
  emptyBody: "Halaman data referensi akan muncul di sini.",
  back: "Kembali ke data referensi",
  notFoundTitle: "Halaman tidak ditemukan",
  notFoundBody: "Alamat ini tidak cocok dengan halaman mana pun.",
};

export const messages: Record<ExtensionLocale, Messages> = { en, id };
