import {
  Activity,
  Gamepad2,
  History,
  LayoutDashboard,
  Rocket,
  Server,
  SlidersHorizontal,
  Zap,
  type LucideIcon,
} from "lucide-react";

export type PageId =
  | "dashboard"
  | "optimize"
  | "background"
  | "startup"
  | "services"
  | "gaming"
  | "tweaks"
  | "restore";

export interface NavItem {
  id: PageId;
  label: string;
  /** Üst çubukta başlığın altında görünen kısa açıklama. */
  description: string;
  icon: LucideIcon;
}

export interface NavGroup {
  label: string;
  items: NavItem[];
}

export const NAV_GROUPS: NavGroup[] = [
  {
    label: "Genel",
    items: [
      {
        id: "dashboard",
        label: "Genel Bakış",
        description: "Canlı performans ve sistem bilgileri",
        icon: LayoutDashboard,
      },
      {
        id: "optimize",
        label: "Tek Tık Optimizasyon",
        description: "Seç, onayla, uygula — tümü geri alınabilir",
        icon: Zap,
      },
    ],
  },
  {
    label: "Yönetim",
    items: [
      {
        id: "background",
        label: "Arka Plan",
        description: "Çalışan süreçler ve kaynak kullanımı",
        icon: Activity,
      },
      {
        id: "startup",
        label: "Başlangıç",
        description: "Windows açılışında çalışan uygulamalar",
        icon: Rocket,
      },
      {
        id: "services",
        label: "Servisler",
        description: "Windows servisleri ve başlangıç türleri",
        icon: Server,
      },
    ],
  },
  {
    label: "Performans",
    items: [
      {
        id: "gaming",
        label: "Oyun Modu",
        description: "Oyun öncesi tek anahtar ile hazırlık",
        icon: Gamepad2,
      },
      {
        id: "tweaks",
        label: "İnce Ayarlar",
        description: "Açıklamalı, geri alınabilir Windows ayarları",
        icon: SlidersHorizontal,
      },
    ],
  },
  {
    label: "Sistem",
    items: [
      {
        id: "restore",
        label: "Geri Yükleme",
        description: "Değişiklik geçmişi, geri alma ve yedekler",
        icon: History,
      },
    ],
  },
];

export const NAV_ITEMS: NavItem[] = NAV_GROUPS.flatMap((group) => group.items);

export function getNavItem(id: PageId): NavItem {
  const item = NAV_ITEMS.find((candidate) => candidate.id === id);
  if (!item) {
    throw new Error(`Bilinmeyen sayfa: ${id}`);
  }
  return item;
}

export function isPageId(value: string): value is PageId {
  return NAV_ITEMS.some((item) => item.id === value);
}
