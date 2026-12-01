package com.overdrive.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * The OverDrive menu (Right Shift).
 * Left: categories with how many are on. Top: search. Middle: icon tiles with switches.
 */
public class MenuScreen extends Screen {
	private static final String ALL = "All";
	private static final String[] TABS = {ALL, HudModule.HUD, HudModule.PLAYER, HudModule.WORLD, HudModule.FEATURES};
	private static final int COLS = 3, ROWS = 3, PER_PAGE = COLS * ROWS;
	private static final int TILE_W = 102, TILE_H = 46, GAP = 5;
	private static final int PW = 430, PH = 214;

	// remembered while the game is open
	private static String tab = ALL;
	private static int page = 0;
	private static String query = "";

	private final List<MenuWidgets.Tile> tiles = new ArrayList<>();
	private ODButton prev, next;
	private EditBox search;
	private int px, py, pages, shown;
	private long openedAt;

	public MenuScreen() {
		super(Component.literal("OverDrive"));
	}

	private List<HudModule> filtered() {
		String q = query.trim().toLowerCase(Locale.ROOT);
		List<HudModule> out = new ArrayList<>();
		for (HudModule m : Modules.ALL) {
			if (!tab.equals(ALL) && !m.category.equals(tab)) continue;
			if (!q.isEmpty() && !m.name.toLowerCase(Locale.ROOT).contains(q) && !m.description.toLowerCase(Locale.ROOT).contains(q)) continue;
			out.add(m);
		}
		return out;
	}

	private int onIn(String category) {
		int n = 0;
		for (HudModule m : Modules.ALL) {
			if ((category.equals(ALL) || m.category.equals(category)) && m.enabled()) n++;
		}
		return n;
	}

	/** Puts the right things on the tiles for the current tab, search and page. */
	private void refresh() {
		List<HudModule> list = filtered();
		shown = list.size();
		pages = Math.max(1, (list.size() + PER_PAGE - 1) / PER_PAGE);
		page = Math.max(0, Math.min(page, pages - 1));
		for (int i = 0; i < tiles.size(); i++) {
			int idx = page * PER_PAGE + i;
			tiles.get(i).set(idx < list.size() ? list.get(idx) : null);
		}
		if (prev != null) {
			prev.visible = next.visible = pages > 1;
		}
	}

	@Override
	protected void init() {
		if (openedAt == 0) openedAt = System.currentTimeMillis();
		px = (this.width - PW) / 2;
		py = Math.max(2, (this.height - PH) / 2);
		tiles.clear();

		// search (top right)
		search = new EditBox(this.font, px + PW - 34 - 112, py + 10, 112, 10, Component.literal("Search"));
		search.setBordered(false);
		search.setMaxLength(32);
		search.setHint(Component.literal("Search..."));
		search.setValue(query);
		search.setResponder(s -> {
			query = s;
			page = 0;
			refresh();
		});
		addRenderableWidget(search);

		// close
		addRenderableWidget(new ODButton(px + PW - 26, py + 6, 16, 16, "x", null, null, false, b -> this.onClose()));

		// sidebar tabs
		int ty = py + 34;
		for (String t : TABS) {
			final String name = t;
			addRenderableWidget(new MenuWidgets.Tab(px + 8, ty, 88, 22, t, () -> tab, () -> onIn(name), b -> {
				tab = name;
				page = 0;
				refresh();
			}));
			ty += 25;
		}

		// sidebar buttons
		addRenderableWidget(new ODButton(px + 8, py + PH - 8 - 20 - 24, 88, 20, "Edit HUD layout", null, null, true,
				b -> this.minecraft.setScreen(new EditHudScreen(this))));
		addRenderableWidget(new ODButton(px + 8, py + PH - 8 - 20, 88, 20, "Reset all", null, null, false, b -> {
			for (HudModule m : Modules.ALL) Config.reset(m);
			Config.save();
		}));

		// tiles
		int gx = px + 104, gy = py + 34;
		for (int i = 0; i < PER_PAGE; i++) {
			MenuWidgets.Tile tile = new MenuWidgets.Tile(gx + (i % COLS) * (TILE_W + GAP), gy + (i / COLS) * (TILE_H + GAP), TILE_W, TILE_H);
			tiles.add(tile);
			addRenderableWidget(tile);
		}

		// pages
		int barY = gy + ROWS * (TILE_H + GAP) + 3;
		int mid = gx + (COLS * TILE_W + (COLS - 1) * GAP) / 2;
		prev = addRenderableWidget(new ODButton(mid - 48, barY, 16, 16, "<", null, null, false, b -> {
			page = (page + pages - 1) % pages;
			refresh();
		}));
		next = addRenderableWidget(new ODButton(mid + 32, barY, 16, 16, ">", null, null, false, b -> {
			page = (page + 1) % pages;
			refresh();
		}));

		refresh();
	}

	@Override
	public boolean mouseScrolled(double mouseX, double mouseY, double scrollX, double scrollY) {
		if (pages > 1 && scrollY != 0) {
			page = scrollY < 0 ? (page + 1) % pages : (page + pages - 1) % pages;
			refresh();
			return true;
		}
		return super.mouseScrolled(mouseX, mouseY, scrollX, scrollY);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		float t = Math.min(1f, (System.currentTimeMillis() - openedAt) / 180f);
		int a1 = (int) (0xA0 * t), a2 = (int) (0xC8 * t);
		g.fillGradient(0, 0, this.width, this.height, (a1 << 24) | 0x0A0612, (a2 << 24) | 0x140A22);
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		// panel
		Theme.box(g, px, py, PW, PH, Theme.PANEL);
		g.fillGradient(px + 1, py, px + PW - 1, py + 2, Theme.PINK, Theme.PURPLE);
		Theme.outline(g, px, py, PW, PH, 0x66B35CF2);

		// header: logo + title + count
		Icons.draw(g, "gauge", px + 10, py + 7, 2, Theme.PINK, 0xFFFFFFFF);
		g.drawString(this.font, "OVERDRIVE", px + 32, py + 8, Theme.PINK, true);
		g.drawString(this.font, "CLIENT", px + 32 + this.font.width("OVERDRIVE "), py + 8, Theme.TEXT, true);
		g.drawString(this.font, onIn(ALL) + " of " + Modules.ALL.size() + " on", px + 32, py + 18, Theme.MUTED, false);

		// search box
		int sx = px + PW - 34 - 112 - 18, sy = py + 6;
		Theme.box(g, sx, sy, 112 + 22, 16, search.isFocused() ? 0xFF3A2858 : Theme.PANEL2);
		if (search.isFocused()) Theme.outline(g, sx, sy, 112 + 22, 16, 0x99F07CD8);
		Icons.draw(g, "search", sx + 5, sy + 4, 1, Theme.MUTED, Theme.MUTED);

		// dividers
		g.fill(px + 8, py + 28, px + PW - 8, py + 29, 0x33B35CF2);
		g.fill(px + 99, py + 34, px + 100, py + PH - 8, 0x22B35CF2);

		// page label / empty search
		int gx = px + 104, gy = py + 34;
		int barY = gy + ROWS * (TILE_H + GAP) + 3;
		int mid = gx + (COLS * TILE_W + (COLS - 1) * GAP) / 2;
		if (pages > 1) {
			g.drawCenteredString(this.font, (page + 1) + " / " + pages, mid, barY + 4, Theme.TEXT);
		}
		if (shown == 0) {
			g.drawCenteredString(this.font, "Nothing matches \"" + query + "\"", mid, gy + 60, Theme.MUTED);
		}
		if (pages > 1) {
			g.drawString(this.font, "Scroll for more", px + PW - 10 - this.font.width("Scroll for more"), barY + 4, 0xFF6E5A8F, false);
		}

		super.render(g, mouseX, mouseY, delta);
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void onClose() {
		Config.save();
		super.onClose();
	}
}
