class_name InteractResult
extends RefCounted
## Outcome of an interaction attempt: success flag, a short message for the HUD and an optional payload.

var success: bool = false
var message: String = ""
var payload: Variant = null


static func ok(msg: String = "", data: Variant = null) -> InteractResult:
	var r := InteractResult.new()
	r.success = true
	r.message = msg
	r.payload = data
	return r


static func fail(msg: String) -> InteractResult:
	var r := InteractResult.new()
	r.success = false
	r.message = msg
	return r
