import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../../l10n/generated/app_localizations.dart';
import '../../l10n/generated/app_localizations_zh.dart';
import '../../shared/theme/app_icons.dart';

/// Where a destination is surfaced in the v3 shell.
///
/// Desktop and compact placement are declared independently: the desktop rail
/// is a wide-screen information architecture, not a scaled-up bottom nav.
enum V3NavPlacement {
  /// Compact bottom-navigation tab.
  mobilePrimary,

  /// Reached from the compact 我的 hub, which re-surfaces these destinations
  /// (§13.3). The legacy more page keeps its route for old deep links but is
  /// no longer a navigation surface.
  mobileMore,

  /// Compact rail entry on wide layouts.
  desktopRail,
}

/// A navigable page plus how the shell should present it.
class V3NavItem {
  const V3NavItem({
    required this.page,
    required this.icon,
    required this.placement,
  });

  final AppPage page;
  final IconData icon;
  final V3NavPlacement placement;

  bool get isEnabled => isPageEnabled(page);

  /// Short labels belong in navigation, not in page headings. Keep the
  /// surrounding localized copy and full page titles unchanged.
  String localizedLabel(BuildContext context) {
    final l =
        Localizations.of<AppLocalizations>(context, AppLocalizations) ??
        AppLocalizationsZh();
    if (l.localeName.toLowerCase().contains('tw')) {
      return switch (page) {
        AppPage.dashboard => '連線',
        AppPage.nodes => '節點',
        AppPage.shop => '套餐',
        AppPage.account => '我的',
        AppPage.more => '更多',
        AppPage.traffic => '流量',
        AppPage.invite => '邀請',
        AppPage.tickets => '工單',
        AppPage.settings => '設定',
        AppPage.orders => '訂單',
        AppPage.giftCard => '兌換中心',
      };
    }
    if (l.localeName.startsWith('zh')) {
      return switch (page) {
        AppPage.dashboard => '连接',
        AppPage.nodes => '节点',
        AppPage.shop => '套餐',
        AppPage.account => '我的',
        AppPage.more => '更多',
        AppPage.traffic => '流量',
        AppPage.invite => '邀请',
        AppPage.tickets => '工单',
        AppPage.settings => '设置',
        AppPage.orders => '订单',
        AppPage.giftCard => '兑换中心',
      };
    }
    return switch (page) {
      AppPage.dashboard => l.connection,
      AppPage.nodes => l.nodes,
      AppPage.shop => l.plans,
      AppPage.account => l.account,
      AppPage.more => l.more,
      AppPage.traffic => l.trafficUsage,
      AppPage.invite => l.inviteFriends,
      AppPage.tickets => l.support,
      AppPage.settings => l.clientSettings,
      AppPage.orders => l.orders,
      AppPage.giftCard => l.giftCardRedemption,
    };
  }
}

// ── Compact IA ──────────────────────────────────────────────────────────────
//
// Four tabs: 连接 / 节点 / 套餐 / 我的. The 更多 tab is retired because the
// account hub already carries the same destinations; 更多's two extras (site
// notices and gift-card redemption) moved onto 我的 as well. The legacy route
// stays parseable, but nothing in the compact shell links to it.
//
// These four are NOT feature-gated: the compact bar always renders all four
// regardless of `panelFeatures`. A bar that loses a tab on one panel and keeps
// it on another makes the same build feel unstable, and a tab appearing
// mid-session (after a remote-config refresh) reads as a glitch. When a
// destination is closed server-side, its page renders the "not available"
// empty state instead — the tab stays where the user learned to find it.

const List<V3NavItem> kMobilePrimary = [
  V3NavItem(
    page: AppPage.dashboard,
    icon: AppIcons.connection,
    placement: V3NavPlacement.mobilePrimary,
  ),
  V3NavItem(
    page: AppPage.nodes,
    icon: AppIcons.nodes,
    placement: V3NavPlacement.mobilePrimary,
  ),
  V3NavItem(
    page: AppPage.shop,
    icon: AppIcons.plans,
    placement: V3NavPlacement.mobilePrimary,
  ),
  V3NavItem(
    page: AppPage.account,
    icon: AppIcons.account,
    placement: V3NavPlacement.mobilePrimary,
  ),
];

/// The overflow destinations, in the order the desktop rail presents its
/// equivalents. The 我的 hub re-surfaces these destinations on compact layouts
/// (§13.3); the nav-model declaration contract reads this list too.
const List<V3NavItem> kMobileMore = [
  // The rail keeps orders adjacent to the shop; this list mirrors the rail's
  // order, so orders leads here too.
  V3NavItem(
    page: AppPage.orders,
    icon: AppIcons.receipt,
    placement: V3NavPlacement.mobileMore,
  ),
  // Compact has no window bar, so the redemption form lives here instead of
  // the desktop title-bar gift button.
  V3NavItem(
    page: AppPage.giftCard,
    icon: AppIcons.gift,
    placement: V3NavPlacement.mobileMore,
  ),
  V3NavItem(
    page: AppPage.traffic,
    icon: AppIcons.chartLine,
    placement: V3NavPlacement.mobileMore,
  ),
  V3NavItem(
    page: AppPage.invite,
    icon: AppIcons.sparkles,
    placement: V3NavPlacement.mobileMore,
  ),
  V3NavItem(
    page: AppPage.tickets,
    icon: AppIcons.support,
    placement: V3NavPlacement.mobileMore,
  ),
  V3NavItem(
    page: AppPage.settings,
    icon: AppIcons.sliders,
    placement: V3NavPlacement.mobileMore,
  ),
];

// ── Desktop IA ──────────────────────────────────────────────────────────────
//
// One flat, uncaptioned list (§2.1's 68dp icon rail: labels ride in tooltips
// and the first-run peek); the account avatar is its own entry point at the
// rail's foot, so it is not part of this list. Settings is a peer destination
// in the list. Icons are the linear outlined set (§5) — the rail is the one
// surface the whole icon language reads from.

const V3NavItem kRailConnect = V3NavItem(
  page: AppPage.dashboard,
  icon: AppIcons.radar,
  placement: V3NavPlacement.desktopRail,
);
const V3NavItem kRailNodes = V3NavItem(
  page: AppPage.nodes,
  icon: AppIcons.nodes,
  placement: V3NavPlacement.desktopRail,
);
const V3NavItem kRailShop = V3NavItem(
  page: AppPage.shop,
  icon: AppIcons.shoppingBag,
  placement: V3NavPlacement.desktopRail,
);
// Adjacent to shop: buy a plan, then verify the order without moving to
// another IA region. The rail entry is feature-gated like every other item.
const V3NavItem kRailOrders = V3NavItem(
  page: AppPage.orders,
  icon: AppIcons.receipt,
  placement: V3NavPlacement.desktopRail,
);
const V3NavItem kRailTraffic = V3NavItem(
  page: AppPage.traffic,
  icon: AppIcons.chartLine,
  placement: V3NavPlacement.desktopRail,
);
const V3NavItem kRailInvite = V3NavItem(
  page: AppPage.invite,
  icon: AppIcons.sparkles,
  placement: V3NavPlacement.desktopRail,
);
const V3NavItem kRailTickets = V3NavItem(
  page: AppPage.tickets,
  icon: AppIcons.support,
  placement: V3NavPlacement.desktopRail,
);
const V3NavItem kRailSettings = V3NavItem(
  page: AppPage.settings,
  icon: AppIcons.sliders,
  placement: V3NavPlacement.desktopRail,
);

const List<V3NavItem> kDesktopRail = [
  kRailConnect,
  kRailNodes,
  kRailShop,
  kRailOrders,
  kRailTraffic,
  kRailInvite,
  kRailTickets,
  kRailSettings,
];

const V3NavItem kAccountDestination = V3NavItem(
  page: AppPage.account,
  icon: AppIcons.user,
  placement: V3NavPlacement.mobilePrimary,
);

/// Stable handles for the navigation surfaces, so widget tests can tap a
/// specific destination instead of matching ambiguous label text (a page header
/// can share a word with the nav item that opens it).
Key railItemKey(AppPage page) => ValueKey('v3-rail-${page.name}');

Key moreRowKey(AppPage page) => ValueKey('v3-more-${page.name}');

/// The compact account hub's long rows (§13.3). Tests tap these to prove the
/// phone can reach every overflow surface through 我的.
Key hubRowKey(AppPage page) => ValueKey('v3-hub-${page.name}');

const Key kAccountCardKey = ValueKey('v3-rail-account-card');

/// The window bar's redemption button, present only when the panel enables
/// gift cards; otherwise the bar keeps its plain V3 mark.
const Key kWindowGiftCardKey = ValueKey('v3-window-gift-card');

/// The enabled subset of [items], in declaration order.
///
/// Used for feature-gated lists only: the desktop rail, the compact 更多 hub.
/// [kMobilePrimary] deliberately bypasses it — see the compact IA note above.
List<V3NavItem> enabledNavItems(List<V3NavItem> items) =>
    items.where((item) => item.isEnabled).toList();

/// Bottom-navigation index for [current], or null when the bottom bar should
/// not be rendered at all.
///
/// A page with no tab of its own highlights 我的, the tab that leads to every
/// secondary destination (§13.3).
int? selectedPrimaryIndex(AppPage current) {
  final primary = kMobilePrimary;
  if (primary.isEmpty) return null;
  int? indexOf(AppPage page) {
    final index = primary.indexWhere((item) => item.page == page);
    return index >= 0 ? index : null;
  }

  final own = indexOf(current);
  if (own != null) return own;
  return indexOf(AppPage.account) ?? 0;
}
