package com.overdrive.client;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.reflect.TypeToken;
import net.fabricmc.loader.api.FabricLoader;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;

/** Saves which HUD parts are on and where they are (config/overdrive.json). */
public final class Config {
	public static final class ModuleState {
		public boolean enabled;
		public int x;
		public int y;

		ModuleState(boolean enabled, int x, int y) {
			this.enabled = enabled;
			this.x = x;
			this.y = y;
		}
	}

	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final Map<String, ModuleState> STATES = new HashMap<>();

	private static Path file() {
		return FabricLoader.getInstance().getConfigDir().resolve("overdrive.json");
	}

	public static void load() {
		STATES.clear();
		try {
			Path f = file();
			if (Files.exists(f)) {
				Map<String, ModuleState> read = GSON.fromJson(Files.readString(f), new TypeToken<Map<String, ModuleState>>() {}.getType());
				if (read != null) STATES.putAll(read);
			}
		} catch (Exception e) {
			OverDriveClient.LOG.warn("Couldn't read overdrive.json, using defaults", e);
		}
	}

	public static void save() {
		try {
			Files.createDirectories(file().getParent());
			Files.writeString(file(), GSON.toJson(STATES));
		} catch (Exception e) {
			OverDriveClient.LOG.warn("Couldn't save overdrive.json", e);
		}
	}

	public static ModuleState get(HudModule m) {
		return STATES.computeIfAbsent(m.id, k -> new ModuleState(m.defaultOn, m.defaultX, m.defaultY));
	}

	public static void reset(HudModule m) {
		STATES.put(m.id, new ModuleState(m.defaultOn, m.defaultX, m.defaultY));
	}
}
