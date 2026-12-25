class_name InteractResult
extends RefCounted
## Outcome of an interaction attempt: success flag plus a short message for the HUD.

var success: bool = false
var message: String = ""


static func ok(msg: String = "") -> InteractResult:
	var r := InteractResult.new()
	r.success = true
	r.message = msg
	return r


static func fail(msg: String) -> InteractResult:
	var r := InteractResult.new()
	r.success = false
	r.message = msg
	return r
