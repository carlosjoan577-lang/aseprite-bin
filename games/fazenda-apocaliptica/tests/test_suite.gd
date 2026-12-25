class_name TestSuite
extends RefCounted
## Minimal test base (no external framework; see docs/DECISIONS.md D-004).
## A suite defines methods named test_*; they may await (tree is available as `tree`).

var tree: SceneTree
var failures: Array[String] = []
var assertions: int = 0


func check(condition: bool, message: String) -> void:
	assertions += 1
	if not condition:
		failures.append(message)


func check_near(actual: float, expected: float, eps: float, message: String) -> void:
	assertions += 1
	if absf(actual - expected) > eps:
		failures.append("%s (got %.4f, expected %.4f +/- %.4f)" % [message, actual, expected, eps])


func physics_frames(count: int) -> void:
	for i in count:
		await tree.physics_frame
