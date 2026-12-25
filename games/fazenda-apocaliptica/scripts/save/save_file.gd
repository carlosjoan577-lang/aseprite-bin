class_name SaveFile
extends RefCounted
## Save files on disk: user://saves/<slot>.sav. Envelope = JSON {magic, version, game, saved_at, day, hour,
## checksum, payload}. `payload` is the game state as a JSON *string* so the SHA-256 covers exactly the stored
## bytes. Writes are atomic (tmp file, previous save kept as .bak) and reads fall back to the .bak.

const MAGIC := "FAZENDA_APOCALIPTICA_SAVE"
const FORMAT_VERSION := 1
const MAX_BYTES := 8 * 1024 * 1024

static var directory: String = "user://saves"


static func valid_slot(slot: String) -> bool:
	var re := RegEx.new()
	re.compile("^[a-z0-9_]{1,24}\\z")
	return re.search(slot) != null


static func path_for(slot: String) -> String:
	return "%s/%s.sav" % [directory, slot]


static func exists(slot: String) -> bool:
	return valid_slot(slot) and (FileAccess.file_exists(path_for(slot)) or FileAccess.file_exists(path_for(slot) + ".bak"))


## Returns "" on success or a message.
static func write(slot: String, state: Dictionary, meta: Dictionary = {}) -> String:
	if not valid_slot(slot):
		return "Nome de slot inválido"
	var payload: String = JSON.stringify(state, "", true)
	var envelope := {
		"magic": MAGIC, "version": FORMAT_VERSION, "game": str(ProjectSettings.get_setting("application/config/version", "")),
		"saved_at": int(Time.get_unix_time_from_system()), "day": int(meta.get("day", 0)), "hour": float(meta.get("hour", 0.0)),
		"checksum": payload.sha256_text(), "payload": payload,
	}
	DirAccess.make_dir_recursive_absolute(directory)
	var final_path: String = path_for(slot)
	var tmp_path: String = final_path + ".tmp"
	var f := FileAccess.open(tmp_path, FileAccess.WRITE)
	if f == null:
		return "Não foi possível gravar (%s)" % error_string(FileAccess.get_open_error())
	f.store_string(JSON.stringify(envelope))
	var wrote_ok: bool = f.get_error() == OK
	f.close()
	if not wrote_ok:
		DirAccess.remove_absolute(tmp_path)
		return "Falha ao escrever o arquivo"
	if FileAccess.file_exists(final_path):
		DirAccess.rename_absolute(final_path, final_path + ".bak")
	if DirAccess.rename_absolute(tmp_path, final_path) != OK:
		if FileAccess.file_exists(final_path + ".bak"):
			DirAccess.rename_absolute(final_path + ".bak", final_path)
		return "Falha ao finalizar o arquivo"
	return ""


## {"ok": bool, "error": String, "state": Dictionary, "meta": Dictionary, "used_backup": bool}
static func read(slot: String) -> Dictionary:
	if not valid_slot(slot):
		return {"ok": false, "error": "Nome de slot inválido"}
	var first: Dictionary = _read_path(path_for(slot))
	if first["ok"]:
		return first
	var backup: Dictionary = _read_path(path_for(slot) + ".bak")
	if backup["ok"]:
		backup["used_backup"] = true
		return backup
	return first if FileAccess.file_exists(path_for(slot)) else {"ok": false, "error": "Nenhum jogo salvo"}


static func delete(slot: String) -> void:
	if valid_slot(slot):
		for suffix in ["", ".bak", ".tmp"]:
			if FileAccess.file_exists(path_for(slot) + suffix):
				DirAccess.remove_absolute(path_for(slot) + suffix)


## Slot with the newest readable save, or "".
static func latest_slot() -> String:
	var best: String = ""
	var best_t: int = -1
	var dir := DirAccess.open(directory)
	if dir == null:
		return ""
	for fname in dir.get_files():
		if not fname.ends_with(".sav"):
			continue
		var slot: String = fname.trim_suffix(".sav")
		var r: Dictionary = read(slot)
		if r["ok"] and int(r["meta"]["saved_at"]) > best_t:
			best_t = int(r["meta"]["saved_at"])
			best = slot
	return best


static func _read_path(path: String) -> Dictionary:
	var fail := func(msg: String) -> Dictionary: return {"ok": false, "error": msg, "used_backup": false}
	if not FileAccess.file_exists(path):
		return fail.call("Arquivo inexistente")
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		return fail.call("Não foi possível abrir o arquivo")
	if f.get_length() > MAX_BYTES:
		return fail.call("Arquivo grande demais")
	var text: String = f.get_as_text()
	f.close()
	var json := JSON.new()
	if json.parse(text) != OK or not json.data is Dictionary:
		return fail.call("Arquivo corrompido (formato)")
	var env: Dictionary = json.data
	if env.get("magic") != MAGIC:
		return fail.call("Não é um save deste jogo")
	if typeof(env.get("version")) not in [TYPE_INT, TYPE_FLOAT] or int(env["version"]) != FORMAT_VERSION:
		return fail.call("Versão de save não suportada")
	if not env.get("payload") is String or not env.get("checksum") is String or (env["payload"] as String).sha256_text() != env["checksum"]:
		return fail.call("Arquivo corrompido (checksum)")
	var inner := JSON.new()
	if inner.parse(env["payload"]) != OK or not inner.data is Dictionary:
		return fail.call("Arquivo corrompido (conteúdo)")
	var meta := {"saved_at": int(env.get("saved_at", 0)), "day": int(env.get("day", 0)), "hour": float(env.get("hour", 0.0)), "game": str(env.get("game", ""))}
	return {"ok": true, "error": "", "state": inner.data, "meta": meta, "used_backup": false}
