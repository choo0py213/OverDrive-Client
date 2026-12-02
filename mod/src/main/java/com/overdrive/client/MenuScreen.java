package com.overdrive.client;

import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * The OverDrive menu (Right Shift), made to look like the OverDrive launcher:
 * a top bar with the logo and BETA pill, a thin icon sidebar, gradient tab pills,
 * mod-style cards with an On / Off pill, and "Page X of Y" at the bottom.
 */
public class MenuScreen extends Screen {
	enum Page { MODS, THEMES, PREFS, CREDITS }

	private static final String ALL = "All";
	private static final String[] CHIPS = {ALL, HudModule.HUD, HudModule.PLAYER, HudModule.WORLD, HudModule.FEATURES};
	private static final int SIDE = 30, TOP = 26;

	// remembered while the game is open
	private static Page page = Page.MODS;
	private static String chip = ALL;
	private static int tilePage = 0;
	private static String query = "";

	private final List<MenuWidgets.Tile> tiles = new ArrayList<>();
	private final List<MenuWidgets.Click> clicks = new ArrayList<>();
	private EditBox search;
	private int px, py, pw, ph, cols, rows, tileW, tileH, pages, shown;
	private long openedAt;

	public MenuScreen() {
		super(Component.literal("OverDrive"));
	}

	// ----- module list -----

	private List<HudModule> filtered() {
		String q = query.trim().toLowerCase(Locale.ROOT);
		List<HudModule> out = new ArrayList<>();
		for (HudModule m : Modules.ALL) {
			if (!chip.equals(ALL) && !m.category.equals(chip)) continue;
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

	private void refreshTiles() {
		List<HudModule> list = filtered();
		int per = Math.max(1, cols * rows);
		shown = list.size();
		pages = Math.max(1, (list.size() + per - 1) / per);
		tilePage = Math.max(0, Math.min(tilePage, pages - 1));
		for (int i = 0; i < tiles.size(); i++) {
			int idx = tilePage * per + i;
			tiles.get(i).set(idx < list.size() ? list.get(idx) : null);
		}
	}

	private void go(Page p) {
		page = p;
		rebuildWidgets();
	}

	private MenuWidgets.Click click(int x, int y, int w, int h, String tip, MenuWidgets.Painter painter, Runnable action) {
		MenuWidgets.Click c = new MenuWidgets.Click(x, y, w, h, "", tip, painter, b -> action.run());
		clicks.add(c);
		return addRenderableWidget(c);
	}

	// ----- layout -----

	@Override
	protected void init() {
		if (openedAt == 0) openedAt = System.currentTimeMillis();
		pw = Math.min(460, this.width - 8);
		ph = Math.min(252, this.height - 8);
		px = (this.width - pw) / 2;
		py = (this.height - ph) / 2;
		tiles.clear();
		clicks.clear();
		search = null;

		sidebar();
		int cx = px + SIDE + 6, cw = pw - SIDE - 12;

		// close (top right, like a window)
		click(px + pw - 18, py + 5, 13, 13, "Close", (g, f, x, y, w, h, hover, t) -> {
			Theme.box(g, x, y, w, h, Theme.mix(Theme.alpha(Theme.PANEL2, 0), 0xFFE0475E, t));
			g.drawCenteredString(f, "x", x + w / 2, y + 3, hover ? 0xFFFFFFFF : Theme.MUTED);
		}, this::onClose);

		switch (page) {
			case MODS -> modsPage(cx, cw);
			case THEMES -> themesPage(cx, cw);
			case PREFS -> prefsPage(cx, cw);
			case CREDITS -> {}
		}
	}

	private void sidebar() {
		int x = px + 5, y = py + TOP + 4;
		sideIcon(x, y, "grid", "Mods", Page.MODS, () -> go(Page.MODS));
		sideIcon(x, y + 24, "pencil", "Edit HUD", null, () -> this.minecraft.setScreen(new EditHudScreen(this)));
		sideIcon(x, y + 48, "palette", "Themes", Page.THEMES, () -> go(Page.THEMES));
		sideIcon(x, y + 72, "info", "Credits", Page.CREDITS, () -> go(Page.CREDITS));
		// settings at the bottom, like the launcher's gear
		sideIcon(x, py + ph - 26, "sliders", "Preferences", Page.PREFS, () -> go(Page.PREFS));
	}

	private void sideIcon(int x, int y, String icon, String tip, Page target, Runnable action) {
		click(x, y, 20, 20, tip, (g, f, bx, by, bw, bh, hover, t) -> {
			boolean active = target != null && page == target;
			if (active) Theme.box(g, bx, by, bw, bh, Theme.PANEL3);
			else if (t > 0.02f) Theme.box(g, bx, by, bw, bh, Theme.alpha(Theme.PANEL3, (int) (0xB0 * t)));
			int c = active ? Theme.PINK : Theme.mix(Theme.MUTED, Theme.TEXT, t);
			Icons.draw(g, icon, bx + 2, by + 2, 2, c, active ? Theme.TEXT : c);
		}, action);
	}

	private void modsPage(int cx, int cw) {
		// tab pills with icons (like the launcher's Mods / Texture packs tabs)
		int x = cx, y = py + TOP + 4;
		for (String c : CHIPS) {
			final String name = c;
			int w = this.font.width(c) + 22;
			click(x, y, w, 16, null, (g, f, bx, by, bw, bh, hover, t) -> {
				boolean active = chip.equals(name);
				if (active) Theme.accentBox(g, bx, by, bw, bh);
				else Theme.box(g, bx, by, bw, bh, Theme.mix(Theme.PANEL2, Theme.PANEL3, t));
				int col = active ? 0xFFFFFFFF : Theme.mix(Theme.MUTED, Theme.TEXT, t);
				Icons.draw(g, name.equals(ALL) ? "grid" : Icons.forCategory(name), bx + 5, by + 4, 1, col, col);
				g.drawString(f, name, bx + 16, by + 4, col, false);
			}, () -> {
				chip = name;
				tilePage = 0;
				refreshTiles();
			});
			x += w + 4;
		}

		// search box, filling the rest of the row (like the launcher)
		int sx = x + 2, sw = cx + cw - sx;
		if (sw >= 50) {
			search = new EditBox(this.font, sx + 15, y + 4, sw - 19, 10, Component.literal("Search"));
			search.setBordered(false);
			search.setMaxLength(32);
			search.setHint(Component.literal("Search..."));
			search.setValue(query);
			search.setResponder(s -> {
				query = s;
				tilePage = 0;
				refreshTiles();
			});
			addRenderableWidget(search);
		}

		// cards: as many as fit
		int gap = 5;
		int top = y + 22, bottom = py + ph - 20;
		cols = Math.max(1, (cw + gap) / (78 + gap));
		tileW = (cw - gap * (cols - 1)) / cols;
		tileH = 54;
		rows = Math.max(1, (bottom - top + gap) / (tileH + gap));
		for (int i = 0; i < cols * rows; i++) {
			MenuWidgets.Tile tile = new MenuWidgets.Tile(cx + (i % cols) * (tileW + gap), top + (i / cols) * (tileH + gap), tileW, tileH);
			tiles.add(tile);
			addRenderableWidget(tile);
		}

		// < Page X of Y >
		int mid = cx + cw / 2, by = py + ph - 16;
		click(mid - 52, by, 16, 13, "Previous page", (g, f, bx, b2, bw, bh, hover, t) -> {
			boolean can = pages > 1;
			Theme.box(g, bx, b2, bw, bh, Theme.mix(Theme.PANEL2, Theme.PANEL3, can ? t : 0));
			g.drawCenteredString(f, "<", bx + bw / 2, b2 + 3, can ? Theme.TEXT : Theme.MUTED);
		}, () -> {
			if (pages <= 1) return;
			tilePage = (tilePage + pages - 1) % pages;
			refreshTiles();
		});
		click(mid + 36, by, 16, 13, "Next page", (g, f, bx, b2, bw, bh, hover, t) -> {
			boolean can = pages > 1;
			Theme.box(g, bx, b2, bw, bh, Theme.mix(Theme.PANEL2, Theme.PANEL3, can ? t : 0));
			g.drawCenteredString(f, ">", bx + bw / 2, b2 + 3, can ? Theme.TEXT : Theme.MUTED);
		}, () -> {
			if (pages <= 1) return;
			tilePage = (tilePage + 1) % pages;
			refreshTiles();
		});
		refreshTiles();
	}

	private void themesPage(int cx, int cw) {
		// theme cards
		int gap = 6, c = 3;
		int w = (cw - gap * (c - 1)) / c, h = 44;
		int y0 = py + TOP + 32;
		for (int i = 0; i < Theme.PRESETS.length; i++) {
			final int idx = i;
			Theme.Preset p = Theme.PRESETS[i];
			click(cx + (i % c) * (w + gap), y0 + (i / c) * (h + gap), w, h, null, (g, f, x, y, bw, bh, hover, t) -> {
				boolean active = Theme.saved.theme == idx;
				Theme.box(g, x, y, bw, bh, Theme.mix(Theme.PANEL2, Theme.PANEL3, t));
				// little preview of the theme
				int vx = x + 4, vy = y + 4, vw = bw - 8, vh = bh - 18;
				Theme.box(g, vx, vy, vw, vh, p.panel() | 0xFF000000);
				g.fill(vx + 1, vy + 1, vx + 16, vy + vh - 1, p.panel2());
				g.fill(vx + 3, vy + 4, vx + 14, vy + 6, p.accent());
				g.fill(vx + 3, vy + 9, vx + 12, vy + 10, p.muted());
				g.fill(vx + 3, vy + 13, vx + 12, vy + 14, p.muted());
				for (int k = 0; k < 3; k++) {
					int tx = vx + 20 + k * ((vw - 24) / 3);
					int tw = (vw - 24) / 3 - 3;
					g.fill(tx, vy + 4, tx + tw, vy + vh - 4, p.panel3());
					g.fill(tx, vy + vh - 8, tx + tw, vy + vh - 4, k == 1 ? p.panel2() : p.accent());
				}
				g.drawString(f, MenuWidgets.fit(f, p.name(), bw - 10), x + 5, y + bh - 12, active ? Theme.PINK : Theme.TEXT, false);
				if (active) Theme.outline(g, x, y, bw, bh, Theme.PINK);
			}, () -> {
				Theme.saved.theme = idx;
				Theme.apply();
				Theme.save();
			});
		}

		// accent colours
		int ay = y0 + 2 * (h + gap) + 18;
		int sx = cx;
		click(sx, ay, 40, 14, "Use the theme's colour", (g, f, x, y, bw, bh, hover, t) -> {
			boolean active = Theme.saved.accent < 0;
			Theme.box(g, x, y, bw, bh, Theme.mix(Theme.PANEL2, Theme.PANEL3, t));
			g.drawCenteredString(f, "Auto", x + bw / 2, y + 3, active ? Theme.PINK : Theme.MUTED);
			if (active) Theme.outline(g, x, y, bw, bh, Theme.PINK);
		}, () -> {
			Theme.saved.accent = -1;
			Theme.apply();
			Theme.save();
		});
		sx += 46;
		for (int i = 0; i < Theme.ACCENTS.length; i++) {
			final int idx = i;
			final int col = Theme.ACCENTS[i];
			click(sx + i * 18, ay, 14, 14, null, (g, f, x, y, bw, bh, hover, t) -> {
				boolean active = Theme.saved.accent == idx;
				if (active) Theme.outline(g, x - 2, y - 2, bw + 4, bh + 4, Theme.TEXT);
				int grow = Math.round(t);
				Theme.box(g, x - grow, y - grow, bw + grow * 2, bh + grow * 2, col);
			}, () -> {
				Theme.saved.accent = idx;
				Theme.apply();
				Theme.save();
			});
		}

		// animations
		int ty = ay + 28;
		toggleRow(cx, ty, cw, "Animations", "Smooth fades and slides in the menu",
				() -> Theme.saved.animations, () -> Theme.saved.animations = !Theme.saved.animations);
	}

	private void prefsPage(int cx, int cw) {
		int y = py + TOP + 22;
		y = toggleRow(cx, y, cw, "Animations", "Smooth fades and slides in the menu",
				() -> Theme.saved.animations, () -> Theme.saved.animations = !Theme.saved.animations);
		y = toggleRow(cx, y, cw, "Dim background", "Darken the game behind this menu",
				() -> Theme.saved.dim, () -> Theme.saved.dim = !Theme.saved.dim);
		y += 4;
		click(cx, y, 110, 18, null, (g, f, x, by, bw, bh, hover, t) -> {
			Theme.accentBox(g, x, by, bw, bh);
			if (t > 0.02f) Theme.box(g, x, by, bw, bh, Theme.alpha(0xFFFFFF, (int) (0x30 * t)));
			g.drawCenteredString(f, "Edit HUD layout", x + bw / 2, by + 5, 0xFFFFFFFF);
		}, () -> this.minecraft.setScreen(new EditHudScreen(this)));
		click(cx + 116, y, 110, 18, null, (g, f, x, by, bw, bh, hover, t) -> {
			Theme.box(g, x, by, bw, bh, Theme.mix(Theme.PANEL2, 0xFFE0475E, t * 0.7f));
			g.drawCenteredString(f, "Reset all modules", x + bw / 2, by + 5, Theme.TEXT);
		}, () -> {
			for (HudModule m : Modules.ALL) Config.reset(m);
			Config.save();
		});
	}

	private interface Flag {
		boolean get();
	}

	private int toggleRow(int x, int y, int w, String title, String desc, Flag value, Runnable flip) {
		float[] slide = {value.get() ? 1f : 0f};
		click(x, y, w, 28, null, (g, f, bx, by, bw, bh, hover, t) -> {
			Theme.box(g, bx, by, bw, bh, Theme.mix(Theme.PANEL2, Theme.PANEL3, t * 0.6f));
			g.drawString(f, title, bx + 7, by + 5, Theme.TEXT, false);
			g.drawString(f, MenuWidgets.fit(f, desc, bw - 40), bx + 7, by + 16, Theme.MUTED, false);
			slide[0] = Theme.approach(slide[0], value.get() ? 1f : 0f);
			MenuWidgets.toggle(g, bx + bw - 26, by + 9, slide[0], hover);
		}, () -> {
			flip.run();
			Theme.save();
		});
		return y + 32;
	}

	// ----- input -----

	@Override
	public boolean mouseScrolled(double mouseX, double mouseY, double scrollX, double scrollY) {
		if (page == Page.MODS && pages > 1 && scrollY != 0) {
			tilePage = scrollY < 0 ? (tilePage + 1) % pages : (tilePage + pages - 1) % pages;
			refreshTiles();
			return true;
		}
		return super.mouseScrolled(mouseX, mouseY, scrollX, scrollY);
	}

	// ----- drawing -----

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		if (!Theme.saved.dim) return;
		float t = Theme.animations() ? Math.min(1f, (System.currentTimeMillis() - openedAt) / 180f) : 1f;
		int a1 = (int) (0x90 * t), a2 = (int) (0xC0 * t);
		g.fillGradient(0, 0, this.width, this.height, (a1 << 24) | 0x05030A, (a2 << 24) | 0x0A0612);
	}

	private String pageTitle() {
		return switch (page) {
			case MODS -> "Mods";
			case THEMES -> "Themes";
			case PREFS -> "Preferences";
			case CREDITS -> "Credits";
		};
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		Font f = this.font;
		// window: dark base with two soft glows, like the launcher background
		Theme.box(g, px, py, pw, ph, Theme.PANEL);
		g.fillGradient(px + 1, py + 1, px + pw - 1, py + ph / 2, Theme.alpha(Theme.PURPLE, 0x26), Theme.alpha(Theme.PURPLE, 0));
		g.fillGradient(px + 1, py + ph / 2, px + pw - 1, py + ph - 1, Theme.alpha(Theme.PINK, 0), Theme.alpha(Theme.PINK, 0x18));
		Theme.outline(g, px, py, pw, ph, Theme.alpha(Theme.PINK, 0x44));

		// top bar: logo, "OverDrive Client", BETA pill ... you, close
		Icons.draw(g, "gauge", px + 7, py + 7, 1, Theme.PINK, Theme.TEXT);
		g.drawString(f, "OverDrive", px + 19, py + 7, Theme.TEXT, true);
		g.drawString(f, "Client", px + 19 + f.width("OverDrive "), py + 7, Theme.MUTED, true);
		int bx = px + 19 + f.width("OverDrive Client") + 5;
		Theme.accentBox(g, bx, py + 5, f.width("BETA 7.0") + 8, 12);
		g.drawString(f, "BETA 7.0", bx + 4, py + 7, 0xFFFFFFFF, false);

		String me = this.minecraft.getUser().getName();
		int mw = f.width(me) + 20;
		int mx = px + pw - 22 - mw;
		Theme.box(g, mx, py + 4, mw, 15, Theme.PANEL2);
		Icons.draw(g, "person", mx + 4, py + 8, 1, Theme.PINK, Theme.TEXT);
		g.drawString(f, me, mx + 15, py + 8, Theme.TEXT, false);
		g.fill(px + 1, py + TOP - 3, px + pw - 1, py + TOP - 2, Theme.alpha(Theme.PINK, 0x1C));

		// content card
		int cx = px + SIDE + 6, cw = pw - SIDE - 12;
		Theme.box(g, px + SIDE, py + TOP, pw - SIDE - 4, ph - TOP - 4, Theme.alpha(Theme.PANEL2, 0x70));

		// page title (not on Mods - the tabs say it there)
		if (page != Page.MODS) g.drawString(f, pageTitle(), cx, py + TOP + 6, Theme.TEXT, true);

		// search box background
		if (search != null) {
			int sx = search.getX() - 15, sw = search.getWidth() + 19, sy = search.getY() - 4;
			boolean focused = search.isFocused();
			Theme.box(g, sx, sy, sw, 16, focused ? Theme.PANEL3 : Theme.PANEL2);
			if (focused) g.fill(sx + 4, sy + 15, sx + sw - 4, sy + 16, Theme.PINK);
			Icons.draw(g, "search", sx + 5, sy + 4, 1, Theme.MUTED, Theme.MUTED);
		}

		// page-specific text
		switch (page) {
			case MODS -> {
				int mid = cx + cw / 2;
				g.drawCenteredString(f, "Page " + (tilePage + 1) + " of " + pages, mid, py + ph - 13, Theme.TEXT);
				String count = onIn(ALL) + " of " + Modules.ALL.size() + " on";
				g.drawString(f, count, cx + cw - f.width(count), py + ph - 13, Theme.MUTED, false);
				if (shown == 0) g.drawCenteredString(f, "Nothing matches \"" + query + "\"", mid, py + ph / 2, Theme.MUTED);
			}
			case THEMES -> {
				g.drawString(f, "Pick a theme", cx, py + TOP + 21, Theme.MUTED, false);
				int ay = py + TOP + 32 + 2 * 50 + 18;
				g.drawString(f, "Accent colour", cx, ay - 11, Theme.MUTED, false);
			}
			case PREFS -> {}
			case CREDITS -> credits(g, cx, cw);
		}

		super.render(g, mouseX, mouseY, delta);

		// card description at the bottom left; button names as a little tooltip
		String tip = null;
		for (MenuWidgets.Tile t : tiles) if (tip == null) tip = t.tip();
		if (tip != null && page == Page.MODS) {
			int maxW = cw / 2 - 60;
			g.drawString(f, MenuWidgets.fit(f, tip, maxW), cx, py + ph - 13, Theme.MUTED, false);
		}
		String label = null;
		for (MenuWidgets.Click c : clicks) if (label == null) label = c.tip();
		if (label != null) {
			int tw = f.width(label) + 8;
			int tx = Math.min(mouseX + 10, this.width - tw - 2), ty = mouseY - 4;
			Theme.box(g, tx, ty, tw, 13, Theme.PANEL3);
			Theme.outline(g, tx, ty, tw, 13, Theme.alpha(Theme.PINK, 0x66));
			g.drawString(f, label, tx + 4, ty + 3, Theme.TEXT, false);
		}
	}

	private void credits(GuiGraphics g, int cx, int cw) {
		Font f = this.font;
		String version = FabricLoader.getInstance().getModContainer("overdrive")
				.map(c -> c.getMetadata().getVersion().getFriendlyString()).orElse("?");
		int y = py + TOP + 24;
		Icons.draw(g, "gauge", cx, y, 3, Theme.PINK, Theme.TEXT);
		g.drawString(f, "OverDrive Client", cx + 32, y + 2, Theme.TEXT, true);
		g.drawString(f, "Version " + version + "  -  Minecraft 1.21.11", cx + 32, y + 14, Theme.MUTED, false);
		y += 38;
		g.drawString(f, "Made by", cx, y, Theme.MUTED, false);
		g.drawString(f, "Choo0py and Pomlo_", cx + f.width("Made by "), y, Theme.PINK, true);
		y += 18;
		String[] lines = {
				"Right Shift  -  open this menu",
				"C  -  zoom (when Zoom is on)",
				"Edit HUD  -  drag HUD parts where you want them",
				"Themes  -  pick colours for the menu and HUD",
		};
		for (String l : lines) {
			g.drawString(f, MenuWidgets.fit(f, l, cw), cx, y, Theme.TEXT, false);
			y += 12;
		}
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void onClose() {
		Config.save();
		Theme.save();
		super.onClose();
	}
}
