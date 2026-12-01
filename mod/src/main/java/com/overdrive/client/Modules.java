package com.overdrive.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.gui.screens.DeathScreen;
import net.minecraft.core.BlockPos;
import net.minecraft.core.component.DataComponents;
import net.minecraft.util.Mth;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;

import java.time.LocalDate;
import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;

/** Everything in the OverDrive menu. */
public final class Modules {
	private Modules() {}

	public static final List<HudModule> ALL = new ArrayList<>();

	private static final long SESSION_START = System.currentTimeMillis();

	// ---------- clicks per second ----------
	private static final ArrayDeque<Long> LEFT = new ArrayDeque<>();
	private static final ArrayDeque<Long> RIGHT = new ArrayDeque<>();
	private static boolean leftWasDown;
	private static boolean rightWasDown;

	/** Called every frame to count clicks. */
	public static void trackClicks(Minecraft mc) {
		long now = System.currentTimeMillis();
		boolean l = mc.mouseHandler.isLeftPressed();
		boolean r = mc.mouseHandler.isRightPressed();
		if (l && !leftWasDown && mc.screen == null) LEFT.add(now);
		if (r && !rightWasDown && mc.screen == null) RIGHT.add(now);
		leftWasDown = l;
		rightWasDown = r;
		while (!LEFT.isEmpty() && now - LEFT.peekFirst() > 1000) LEFT.pollFirst();
		while (!RIGHT.isEmpty() && now - RIGHT.peekFirst() > 1000) RIGHT.pollFirst();
	}

	// ---------- speed (worked out every tick) ----------
	private static double lastX, lastY, lastZ, speed, vspeed;
	private static boolean haveLast;

	// ---------- reach + combo (from hits you land) ----------
	private static double lastReach = -1;
	private static long lastHitAt;
	private static int combo;
	private static int lastHurtTime;

	/** Called when you hit something. */
	public static void onAttack(Minecraft mc, Player pl, Entity target) {
		long now = System.currentTimeMillis();
		if (mc.hitResult instanceof EntityHitResult ehr && ehr.getEntity() == target) {
			lastReach = ehr.getLocation().distanceTo(pl.getEyePosition());
		} else {
			lastReach = pl.distanceTo(target);
		}
		combo = now - lastHitAt < 2000 ? combo + 1 : 1;
		lastHitAt = now;
	}

	/** Runs every game tick. */
	public static void tick(Minecraft mc) {
		Player pl = mc.player;
		if (pl == null) {
			haveLast = false;
		} else {
			if (haveLast) {
				double dx = pl.getX() - lastX, dz = pl.getZ() - lastZ;
				double now = Math.sqrt(dx * dx + dz * dz) * 20.0;
				speed = speed * 0.6 + now * 0.4;
				vspeed = vspeed * 0.5 + (pl.getY() - lastY) * 20.0 * 0.5;
			}
			lastX = pl.getX();
			lastY = pl.getY();
			lastZ = pl.getZ();
			haveLast = true;
			// getting hit ends your combo
			if (pl.hurtTime > lastHurtTime) combo = 0;
			lastHurtTime = pl.hurtTime;
			if (System.currentTimeMillis() - lastHitAt > 3000) combo = 0;
		}
		for (HudModule m : ALL) {
			m.tick(mc, m.enabled());
		}
	}

	// ---------- simple "LABEL value" boxes ----------
	private static int nextSlot;

	/** Where a new HUD part starts out: in columns down the right side. */
	private static int slotX(int slot) {
		return -4 - (slot / 6) * 128;
	}

	private static int slotY(int slot) {
		return 175 + (slot % 6) * 17;
	}

	interface Value {
		String get(Minecraft mc, Player pl);
	}

	static class TextModule extends HudModule {
		private final String label;
		private final Value value;
		private final String example;

		TextModule(String id, String name, String description, String category, boolean on, int x, int y, String label, String example, Value value) {
			super(id, name, description, category, on, x, y);
			this.label = label;
			this.value = value;
			this.example = example;
		}

		/** New parts: off at first, placed in the next free spot. */
		TextModule(String id, String name, String description, String category, String label, String example, Value value) {
			this(id, name, description, category, false, slotX(nextSlot), slotY(nextSlot++), label, example, value);
		}

		private String text(Minecraft mc) {
			if (mc.player == null || mc.level == null) return example;
			try {
				String v = value.get(mc, mc.player);
				return v == null ? example : v;
			} catch (RuntimeException e) {
				return "-";
			}
		}

		@Override
		public int width(Minecraft mc) {
			Font f = mc.font;
			return f.width(label) + 4 + f.width(text(mc)) + 12;
		}

		@Override
		public int height(Minecraft mc) {
			return 15;
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {
			Font f = mc.font;
			String v = text(mc);
			int w = f.width(label) + 4 + f.width(v) + 12;
			Theme.box(g, x, y, w, 15, Theme.BOX);
			g.fill(x, y + 3, x + 2, y + 12, Theme.PINK);
			g.drawString(f, label, x + 6, y + 4, Theme.PINK, true);
			g.drawString(f, v, x + 6 + f.width(label) + 4, y + 4, Theme.TEXT, true);
		}
	}

	private static TextModule text(String id, String name, String description, String category, String label, String example, Value value) {
		TextModule m = new TextModule(id, name, description, category, label, example, value);
		ALL.add(m);
		return m;
	}

	private static int countWhere(Player pl, java.util.function.Predicate<ItemStack> test) {
		int n = 0;
		var inv = pl.getInventory();
		for (int i = 0; i < inv.getContainerSize(); i++) {
			ItemStack s = inv.getItem(i);
			if (!s.isEmpty() && test.test(s)) n += s.getCount();
		}
		return n;
	}

	private static String title(String s) {
		s = s.replace('_', ' ');
		return s.isEmpty() ? s : Character.toUpperCase(s.charAt(0)) + s.substring(1);
	}

	private static final DateTimeFormatter CLOCK = DateTimeFormatter.ofPattern("h:mm a");
	private static final DateTimeFormatter DATE = DateTimeFormatter.ofPattern("EEE, MMM d");

	// features other parts need to know about
	public static final HudModule.Feature FULLBRIGHT;
	public static final HudModule.Feature CROSSHAIR;

	static {
		// ===== the first ones (same ids, so saved settings still work) =====
		ALL.add(new TextModule("fps", "FPS", "Frames per second", HudModule.HUD, true, 4, 4, "FPS", "144",
				(mc, pl) -> String.valueOf(mc.getFps())));
		ALL.add(new TextModule("cps", "CPS", "Clicks per second", HudModule.HUD, true, 4, 21, "CPS", "0 | 0",
				(mc, pl) -> LEFT.size() + " | " + RIGHT.size()));
		ALL.add(new TextModule("coords", "Coordinates", "Where you are", HudModule.PLAYER, true, 4, 38, "XYZ", "0 64 0",
				(mc, pl) -> pl.getBlockX() + " " + pl.getBlockY() + " " + pl.getBlockZ()));
		ALL.add(new TextModule("direction", "Direction", "Which way you face", HudModule.PLAYER, false, 4, 55, "DIR", "North",
				(mc, pl) -> title(pl.getDirection().getSerializedName())));
		ALL.add(new TextModule("saturation", "Saturation", "Hunger and saturation", HudModule.PLAYER, true, 4, 72, "FOOD", "20  sat 5.0",
				(mc, pl) -> pl.getFoodData().getFoodLevel() + "  sat " + String.format("%.1f", pl.getFoodData().getSaturationLevel())));
		ALL.add(new TextModule("ping", "Ping", "Your connection to the server", HudModule.WORLD, false, 4, 89, "PING", "0 ms",
				(mc, pl) -> {
					if (mc.getConnection() == null) return "0 ms";
					PlayerInfo info = mc.getConnection().getPlayerInfo(pl.getUUID());
					return (info == null ? 0 : info.getLatency()) + " ms";
				}));
		ALL.add(new TextModule("clock", "Clock", "Real-life time", HudModule.HUD, false, 4, 106, "TIME", "12:00 PM",
				(mc, pl) -> LocalTime.now().format(CLOCK)));
		ALL.add(new TextModule("memory", "Memory", "How much RAM the game uses", HudModule.HUD, false, 4, 123, "MEM", "40%  1600/4096 MB",
				(mc, pl) -> {
					Runtime rt = Runtime.getRuntime();
					long used = (rt.totalMemory() - rt.freeMemory()) / 1048576L;
					long max = rt.maxMemory() / 1048576L;
					return (used * 100 / Math.max(1, max)) + "%  " + used + "/" + max + " MB";
				}));
		ALL.add(new Keystrokes());
		ALL.add(new Armour());
		ALL.add(new Potions());

		// ===== 24 new HUD parts =====
		ALL.add(new Compass());
		text("speed", "Speed", "How fast you're moving", HudModule.PLAYER, "SPEED", "4.3 b/s",
				(mc, pl) -> String.format("%.1f b/s", speed));
		text("health", "Health", "Your health", HudModule.PLAYER, "HP", "20.0 / 20",
				(mc, pl) -> String.format("%.1f / %.0f", pl.getHealth(), pl.getMaxHealth()));
		text("armour_points", "Armour points", "Total armour protection", HudModule.PLAYER, "ARMOUR", "20",
				(mc, pl) -> String.valueOf(pl.getArmorValue()));
		text("xp", "XP level", "Your experience level", HudModule.PLAYER, "XP", "30",
				(mc, pl) -> String.valueOf(pl.experienceLevel));
		text("held", "Held item count", "How many of your held item you have", HudModule.PLAYER, "HELD", "64",
				(mc, pl) -> {
					ItemStack s = pl.getMainHandItem();
					return s.isEmpty() ? "-" : String.valueOf(pl.getInventory().countItem(s.getItem()));
				});
		text("arrows", "Arrow count", "Arrows in your inventory", HudModule.PLAYER, "ARROWS", "64",
				(mc, pl) -> String.valueOf(pl.getInventory().countItem(Items.ARROW)));
		text("totems", "Totem count", "Totems of Undying you have", HudModule.PLAYER, "TOTEMS", "1",
				(mc, pl) -> String.valueOf(pl.getInventory().countItem(Items.TOTEM_OF_UNDYING)));
		text("rotation", "Rotation", "Yaw and pitch", HudModule.PLAYER, "ROT", "90.0  0.0",
				(mc, pl) -> String.format("%.1f  %.1f", Mth.wrapDegrees(pl.getYRot()), pl.getXRot()));
		text("movement", "Movement", "Sprinting, sneaking, swimming...", HudModule.PLAYER, "MOVE", "Sprinting",
				(mc, pl) -> pl.isSwimming() ? "Swimming" : pl.isPassenger() ? "Riding" : pl.isCrouching() ? "Sneaking"
						: pl.isSprinting() ? "Sprinting" : !pl.onGround() ? "In the air" : "Walking");
		text("cooldown", "Attack cooldown", "When your hit is fully charged", HudModule.HUD, "HIT", "100%",
				(mc, pl) -> Math.round(pl.getAttackStrengthScale(0f) * 100) + "%");
		text("session", "Session time", "How long you've been playing", HudModule.HUD, "PLAYED", "0:12:34",
				(mc, pl) -> {
					long s = (System.currentTimeMillis() - SESSION_START) / 1000;
					return (s / 3600) + ":" + String.format("%02d:%02d", (s / 60) % 60, s % 60);
				});
		text("date", "Date", "Today's date", HudModule.HUD, "DATE", "Sun, Nov 29",
				(mc, pl) -> LocalDate.now().format(DATE));
		text("biome", "Biome", "The biome you're in", HudModule.WORLD, "BIOME", "Plains",
				(mc, pl) -> {
					String n = mc.level.getBiome(pl.blockPosition()).getRegisteredName();
					return title(n.substring(n.indexOf(':') + 1));
				});
		text("light", "Light level", "Light where you stand (mobs spawn at 0)", HudModule.WORLD, "LIGHT", "15",
				(mc, pl) -> String.valueOf(mc.level.getMaxLocalRawBrightness(pl.blockPosition())));
		text("day", "Day counter", "Which Minecraft day it is", HudModule.WORLD, "DAY", "1",
				(mc, pl) -> String.valueOf(mc.level.getDayTime() / 24000L + 1));
		text("game_time", "Game time", "The time in Minecraft", HudModule.WORLD, "MC TIME", "6:00",
				(mc, pl) -> {
					long t = mc.level.getDayTime() % 24000L;
					long hours = (t / 1000 + 6) % 24;
					long mins = (t % 1000) * 60 / 1000;
					return hours + ":" + String.format("%02d", mins);
				});
		text("weather", "Weather", "Clear, rain or thunder", HudModule.WORLD, "WEATHER", "Clear",
				(mc, pl) -> mc.level.isThundering() ? "Thunder" : mc.level.isRaining() ? "Rain" : "Clear");
		text("server", "Server", "The server you're on", HudModule.WORLD, "SERVER", "Singleplayer",
				(mc, pl) -> {
					if (mc.hasSingleplayerServer()) return "Singleplayer";
					ServerData d = mc.getCurrentServer();
					return d == null ? "-" : d.ip;
				});
		text("players", "Players online", "How many players are on", HudModule.WORLD, "ONLINE", "1",
				(mc, pl) -> mc.getConnection() == null ? "1" : String.valueOf(mc.getConnection().getOnlinePlayers().size()));
		text("entities", "Entity count", "Mobs and things loaded around you", HudModule.WORLD, "ENTITIES", "120",
				(mc, pl) -> String.valueOf(mc.level.getEntityCount()));
		text("chunk", "Chunk", "Which chunk you're in", HudModule.WORLD, "CHUNK", "0 0",
				(mc, pl) -> (pl.getBlockX() >> 4) + " " + (pl.getBlockZ() >> 4));
		text("nether_coords", "Nether coords", "Matching spot in the Nether / Overworld", HudModule.WORLD, "PORTAL", "Nether 0 0",
				(mc, pl) -> mc.level.dimension() == Level.NETHER
						? "Overworld " + (pl.getBlockX() * 8) + " " + (pl.getBlockZ() * 8)
						: "Nether " + Math.floorDiv(pl.getBlockX(), 8) + " " + Math.floorDiv(pl.getBlockZ(), 8));
		text("looking_at", "Looking at", "The block or mob in your crosshair", HudModule.WORLD, "TARGET", "Stone",
				(mc, pl) -> {
					Entity e = mc.crosshairPickEntity;
					if (e != null) return e.getName().getString();
					HitResult hit = mc.hitResult;
					if (hit instanceof BlockHitResult b && hit.getType() == HitResult.Type.BLOCK) {
						BlockPos p = b.getBlockPos();
						return mc.level.getBlockState(p).getBlock().getName().getString();
					}
					return "-";
				});

		// ===== 21 more HUD parts =====
		text("absorption", "Absorption", "Extra golden hearts", HudModule.PLAYER, "GOLD HP", "4.0",
				(mc, pl) -> String.format("%.1f", pl.getAbsorptionAmount()));
		text("air", "Air", "Breath left underwater", HudModule.PLAYER, "AIR", "300 / 300",
				(mc, pl) -> pl.getAirSupply() + " / " + pl.getMaxAirSupply());
		text("fall", "Fall distance", "How far you've fallen", HudModule.PLAYER, "FALL", "0.0",
				(mc, pl) -> String.format("%.1f", (double) pl.fallDistance));
		text("vspeed", "Vertical speed", "How fast you go up or down", HudModule.PLAYER, "V-SPEED", "0.0 b/s",
				(mc, pl) -> String.format("%.1f b/s", vspeed));
		text("offhand", "Offhand", "What's in your offhand", HudModule.PLAYER, "OFFHAND", "Shield",
				(mc, pl) -> {
					ItemStack s = pl.getOffhandItem();
					return s.isEmpty() ? "-" : s.getHoverName().getString() + (s.getCount() > 1 ? " x" + s.getCount() : "");
				});
		text("held_durability", "Held durability", "Uses left on your held item", HudModule.PLAYER, "DURABILITY", "1561",
				(mc, pl) -> {
					ItemStack s = pl.getMainHandItem();
					return s.isDamageableItem() ? (s.getMaxDamage() - s.getDamageValue()) + " / " + s.getMaxDamage() : "-";
				});
		text("pearls", "Ender pearls", "Pearls in your inventory", HudModule.PLAYER, "PEARLS", "16",
				(mc, pl) -> String.valueOf(pl.getInventory().countItem(Items.ENDER_PEARL)));
		text("gapples", "Golden apples", "Golden apples you have", HudModule.PLAYER, "GAPPLES", "8",
				(mc, pl) -> String.valueOf(pl.getInventory().countItem(Items.GOLDEN_APPLE) + pl.getInventory().countItem(Items.ENCHANTED_GOLDEN_APPLE)));
		text("fireworks", "Fireworks", "Rockets for your elytra", HudModule.PLAYER, "ROCKETS", "64",
				(mc, pl) -> String.valueOf(pl.getInventory().countItem(Items.FIREWORK_ROCKET)));
		text("blocks", "Block count", "Blocks you can place", HudModule.PLAYER, "BLOCKS", "128",
				(mc, pl) -> String.valueOf(countWhere(pl, s -> s.getItem() instanceof BlockItem)));
		text("food_count", "Food count", "Food in your inventory", HudModule.PLAYER, "FOOD ITEMS", "32",
				(mc, pl) -> String.valueOf(countWhere(pl, s -> s.has(DataComponents.FOOD))));
		text("target_health", "Target health", "Health of the mob you look at", HudModule.PLAYER, "TARGET HP", "20 / 20",
				(mc, pl) -> mc.crosshairPickEntity instanceof LivingEntity le
						? String.format("%.0f / %.0f", le.getHealth(), le.getMaxHealth()) : "-");
		text("reach", "Reach", "How far away your last hit landed", HudModule.PLAYER, "REACH", "3.00",
				(mc, pl) -> lastReach < 0 ? "-" : String.format("%.2f", lastReach));
		text("combo", "Combo", "Hits in a row without getting hit", HudModule.PLAYER, "COMBO", "0",
				(mc, pl) -> String.valueOf(combo));
		text("difficulty", "Difficulty", "Peaceful, Easy, Normal or Hard", HudModule.WORLD, "DIFFICULTY", "Normal",
				(mc, pl) -> mc.level.getDifficulty().getDisplayName().getString());
		text("gamemode", "Game mode", "Survival, Creative...", HudModule.WORLD, "MODE", "Survival",
				(mc, pl) -> mc.gameMode == null ? "-" : title(mc.gameMode.getPlayerMode().getName()));
		text("dimension", "Dimension", "Overworld, Nether or End", HudModule.WORLD, "DIM", "Overworld",
				(mc, pl) -> mc.level.dimension() == Level.NETHER ? "Nether"
						: mc.level.dimension() == Level.END ? "The End"
						: mc.level.dimension() == Level.OVERWORLD ? "Overworld" : "Other");
		text("chunks", "Loaded chunks", "Chunks loaded around you", HudModule.WORLD, "CHUNKS", "441",
				(mc, pl) -> String.valueOf(mc.level.getChunkSource().getLoadedChunksCount()));
		text("brand", "Server software", "What the server runs on", HudModule.WORLD, "BRAND", "vanilla",
				(mc, pl) -> {
					if (mc.getConnection() == null) return "-";
					String b = mc.getConnection().serverBrand();
					return b == null ? "-" : b;
				});
		text("frametime", "Frame time", "Milliseconds per frame", HudModule.HUD, "FRAME", "6.9 ms",
				(mc, pl) -> String.format("%.1f ms", 1000.0 / Math.max(1, mc.getFps())));
		ALL.add(new Stopwatch());

		// ===== features =====
		ALL.add(new Zoom());
		ALL.add(new ToggleSprint());
		FULLBRIGHT = new Fullbright();
		ALL.add(FULLBRIGHT);
		CROSSHAIR = new HudModule.Feature("crosshair", "Custom crosshair", "A pink OverDrive crosshair", false) {};
		ALL.add(CROSSHAIR);
		ALL.add(new ToggleSneak());
		ALL.add(new NoBobbing());
		ALL.add(new Cinematic());
		ALL.add(new AutoRespawn());
	}

	// ---------- compass bar ----------
	static final class Compass extends HudModule {
		private static final String[] NAMES = {"N", "NE", "E", "SE", "S", "SW", "W", "NW"};

		Compass() {
			super("compass", "Compass", "A Lunar-style compass bar", HudModule.HUD, false, -4, 4 + 80 + 90);
		}

		@Override
		public int width(Minecraft mc) {
			return 160;
		}

		@Override
		public int height(Minecraft mc) {
			return 18;
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {
			int w = 160, h = 18, cx = x + w / 2;
			Theme.box(g, x, y, w, h, Theme.BOX);
			float yaw = mc.player == null ? 180f : mc.player.getYRot();
			float heading = ((Mth.wrapDegrees(yaw) + 180f) % 360f + 360f) % 360f;
			for (int a = 0; a < 360; a += 15) {
				float diff = Mth.wrapDegrees(a - heading);
				if (Math.abs(diff) > 70) continue;
				int px = cx + Math.round(diff * (w / 2f - 8) / 70f);
				if (a % 45 == 0) {
					String n = NAMES[a / 45];
					int color = a % 90 == 0 ? Theme.PINK : Theme.TEXT;
					g.drawCenteredString(mc.font, n, px, y + 5, color);
				} else {
					g.fill(px, y + 7, px + 1, y + 11, Theme.MUTED);
				}
			}
			g.fill(cx, y + 1, cx + 1, y + 4, Theme.PINK);
			g.fill(cx, y + h - 4, cx + 1, y + h - 1, Theme.PINK);
		}
	}

	// ---------- keystrokes (WASD, mouse buttons, space) ----------
	static final class Keystrokes extends HudModule {
		Keystrokes() {
			super("keystrokes", "Keystrokes", "Shows the keys you press", HudModule.HUD, true, -4, 4);
		}

		@Override
		public int width(Minecraft mc) {
			return 64;
		}

		@Override
		public int height(Minecraft mc) {
			return 20 * 3 + 2 * 3 + 10;
		}

		private static void key(GuiGraphics g, Font f, int x, int y, int w, int h, String label, boolean down) {
			Theme.box(g, x, y, w, h, down ? Theme.BOX_ON : Theme.BOX);
			if (!label.isEmpty()) {
				g.drawCenteredString(f, label, x + w / 2, y + (h - 8) / 2, down ? 0xFFFFFFFF : Theme.TEXT);
			}
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {
			Font f = mc.font;
			var o = mc.options;
			key(g, f, x + 22, y, 20, 20, "W", o.keyUp.isDown());
			key(g, f, x, y + 22, 20, 20, "A", o.keyLeft.isDown());
			key(g, f, x + 22, y + 22, 20, 20, "S", o.keyDown.isDown());
			key(g, f, x + 44, y + 22, 20, 20, "D", o.keyRight.isDown());
			key(g, f, x, y + 44, 31, 20, "", o.keyAttack.isDown());
			key(g, f, x + 33, y + 44, 31, 20, "", o.keyUse.isDown());
			g.drawCenteredString(f, "LMB", x + 15, y + 46, Theme.TEXT);
			g.drawCenteredString(f, String.valueOf(LEFT.size()), x + 15, y + 55, Theme.MUTED);
			g.drawCenteredString(f, "RMB", x + 49, y + 46, Theme.TEXT);
			g.drawCenteredString(f, String.valueOf(RIGHT.size()), x + 49, y + 55, Theme.MUTED);
			key(g, f, x, y + 66, 64, 10, "", o.keyJump.isDown());
			g.fill(x + 22, y + 70, x + 42, y + 71, Theme.TEXT);
		}
	}

	// ---------- armour with durability ----------
	static final class Armour extends HudModule {
		private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET, EquipmentSlot.MAINHAND};

		Armour() {
			super("armour", "Armour", "Your armour and held item durability", HudModule.HUD, true, -4, 84);
		}

		@Override
		public int width(Minecraft mc) {
			return 18 + mc.font.width("1561");
		}

		@Override
		public int height(Minecraft mc) {
			return SLOTS.length * 17;
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {
			Font f = mc.font;
			Player pl = mc.player;
			int row = 0;
			for (EquipmentSlot slot : SLOTS) {
				ItemStack stack = pl == null ? ItemStack.EMPTY : pl.getItemBySlot(slot);
				int ry = y + row * 17;
				if (stack.isEmpty()) {
					if (preview) Theme.box(g, x, ry, 16, 16, Theme.BOX);
				} else {
					g.renderItem(stack, x, ry);
					if (stack.isDamageableItem()) {
						int left = stack.getMaxDamage() - stack.getDamageValue();
						float part = left / (float) stack.getMaxDamage();
						int color = part > 0.5f ? Theme.TEXT : part > 0.2f ? 0xFFFFD166 : 0xFFFF6B6B;
						g.drawString(f, String.valueOf(left), x + 18, ry + 4, color, true);
					} else if (stack.getCount() > 1) {
						g.drawString(f, String.valueOf(stack.getCount()), x + 18, ry + 4, Theme.TEXT, true);
					}
				}
				row++;
			}
		}
	}

	// ---------- potion effects ----------
	static final class Potions extends HudModule {
		private static final String[] ROMAN = {"", " II", " III", " IV", " V", " VI", " VII", " VIII", " IX", " X"};

		Potions() {
			super("potions", "Potions", "Active effects and time left", HudModule.HUD, true, 4, 140);
		}

		private List<String> lines(Minecraft mc, boolean preview) {
			List<String> out = new ArrayList<>();
			Player pl = mc.player;
			if (pl != null) {
				for (MobEffectInstance e : pl.getActiveEffects()) {
					if (FULLBRIGHT.enabled() && e.is(MobEffects.NIGHT_VISION)) continue;
					String name = e.getEffect().value().getDisplayName().getString();
					int amp = e.getAmplifier();
					name += amp < ROMAN.length ? ROMAN[amp] : " " + (amp + 1);
					String time;
					if (e.isInfiniteDuration()) {
						time = "**:**";
					} else {
						int secs = e.getDuration() / 20;
						time = (secs / 60) + ":" + String.format("%02d", secs % 60);
					}
					out.add(name + "  " + time);
				}
			}
			if (out.isEmpty() && preview) out.add("Speed II  1:30");
			return out;
		}

		@Override
		public int width(Minecraft mc) {
			int w = 60;
			for (String s : lines(mc, true)) w = Math.max(w, mc.font.width(s) + 12);
			return w;
		}

		@Override
		public int height(Minecraft mc) {
			return Math.max(1, lines(mc, true).size()) * 13 + 2;
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {
			List<String> lines = lines(mc, preview);
			if (lines.isEmpty()) return;
			int w = width(mc);
			Theme.box(g, x, y, w, lines.size() * 13 + 2, Theme.BOX);
			g.fill(x, y + 3, x + 2, y + lines.size() * 13 - 1, Theme.PURPLE);
			for (int i = 0; i < lines.size(); i++) {
				g.drawString(mc.font, lines.get(i), x + 6, y + 4 + i * 13, Theme.TEXT, true);
			}
		}
	}

	// ---------- features ----------

	/** Hold C (changeable in Controls) to zoom in, with smooth camera. */
	static final class Zoom extends HudModule.Feature {
		private boolean zooming;
		private int savedFov;
		private boolean savedSmooth;

		Zoom() {
			super("zoom", "Zoom", "Hold C to zoom in", true);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			boolean want = enabled && mc.player != null && mc.screen == null && OverDriveClient.zoomKey != null && OverDriveClient.zoomKey.isDown();
			if (want && !zooming) {
				savedFov = mc.options.fov().get();
				savedSmooth = mc.options.smoothCamera;
				mc.options.fov().set(30);
				mc.options.smoothCamera = true;
				zooming = true;
			} else if (!want && zooming) {
				mc.options.fov().set(savedFov);
				mc.options.smoothCamera = savedSmooth;
				zooming = false;
			}
		}
	}

	/** Always sprint when you walk forward. */
	static final class ToggleSprint extends HudModule.Feature {
		private boolean holding;

		ToggleSprint() {
			super("toggle_sprint", "Toggle Sprint", "Always sprint when walking forward", false);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			if (enabled && mc.player != null && mc.screen == null) {
				mc.options.keySprint.setDown(true);
				holding = true;
			} else if (holding) {
				mc.options.keySprint.setDown(false);
				holding = false;
			}
		}
	}

	/** See in the dark (night vision only on your screen). */
	static final class Fullbright extends HudModule.Feature {
		private boolean added;

		Fullbright() {
			super("fullbright", "Fullbright", "See clearly in the dark", false);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			Player pl = mc.player;
			if (pl == null) {
				added = false;
				return;
			}
			if (enabled) {
				MobEffectInstance cur = pl.getEffect(MobEffects.NIGHT_VISION);
				if (cur == null || (!cur.isInfiniteDuration() && cur.getDuration() < 400)) {
					pl.addEffect(new MobEffectInstance(MobEffects.NIGHT_VISION, 1200, 0, false, false, false));
					added = true;
				}
			} else if (added) {
				pl.removeEffect(MobEffects.NIGHT_VISION);
				added = false;
			}
		}
	}

	// ---------- stopwatch (starts when you turn it on) ----------
	static final class Stopwatch extends TextModule {
		private long started;

		Stopwatch() {
			super("stopwatch", "Stopwatch", "Starts counting when turned on", HudModule.HUD, "TIMER", "0:00.0", (mc, pl) -> "0:00.0");
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			if (enabled && started == 0) started = System.currentTimeMillis();
			if (!enabled) started = 0;
		}

		@Override
		public int width(Minecraft mc) {
			Font f = mc.font;
			return f.width("TIMER") + 4 + f.width(value()) + 12;
		}

		private String value() {
			long ms = started == 0 ? 0 : System.currentTimeMillis() - started;
			long s = ms / 1000;
			return (s / 60) + ":" + String.format("%02d.%d", s % 60, (ms / 100) % 10);
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {
			Font f = mc.font;
			String v = value();
			int w = f.width("TIMER") + 4 + f.width(v) + 12;
			Theme.box(g, x, y, w, 15, Theme.BOX);
			g.fill(x, y + 3, x + 2, y + 12, Theme.PINK);
			g.drawString(f, "TIMER", x + 6, y + 4, Theme.PINK, true);
			g.drawString(f, v, x + 6 + f.width("TIMER") + 4, y + 4, Theme.TEXT, true);
		}
	}

	/** Press sneak once to keep sneaking, press again to stop. */
	static final class ToggleSneak extends HudModule.Feature {
		private boolean sneaking;

		ToggleSneak() {
			super("toggle_sneak", "Toggle Sneak", "Press sneak once to keep sneaking", false);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			if (enabled && mc.player != null) {
				while (mc.options.keyShift.consumeClick()) sneaking = !sneaking;
				if (mc.screen == null) mc.options.keyShift.setDown(sneaking);
			} else if (sneaking) {
				sneaking = false;
				mc.options.keyShift.setDown(false);
			}
		}
	}

	/** Turns off the camera bobbing when you walk. */
	static final class NoBobbing extends HudModule.Feature {
		private boolean applied;
		private boolean saved;

		NoBobbing() {
			super("no_bobbing", "No view bobbing", "Stops the camera bouncing as you walk", false);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			if (enabled && !applied) {
				saved = mc.options.bobView().get();
				mc.options.bobView().set(false);
				applied = true;
			} else if (!enabled && applied) {
				mc.options.bobView().set(saved);
				applied = false;
			}
		}
	}

	/** Smooth, slow camera movement, great for recording. */
	static final class Cinematic extends HudModule.Feature {
		private boolean applied;
		private boolean saved;

		Cinematic() {
			super("cinematic", "Cinematic camera", "Smooth camera, great for videos", false);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			if (enabled && !applied) {
				saved = mc.options.smoothCamera;
				mc.options.smoothCamera = true;
				applied = true;
			} else if (!enabled && applied) {
				mc.options.smoothCamera = saved;
				applied = false;
			}
		}
	}

	/** Respawns right away when you die. */
	static final class AutoRespawn extends HudModule.Feature {
		private long lastTry;

		AutoRespawn() {
			super("auto_respawn", "Auto respawn", "Skip the death screen", false);
		}

		@Override
		public void tick(Minecraft mc, boolean enabled) {
			if (!enabled || mc.player == null || !(mc.screen instanceof DeathScreen)) return;
			long now = System.currentTimeMillis();
			if (now - lastTry < 1500) return;
			lastTry = now;
			mc.player.respawn();
			mc.setScreen(null);
		}
	}
}
