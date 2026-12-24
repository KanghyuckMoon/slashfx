## Plays a slashfx flipbook on a quad that faces the camera.
## Put flipbook.png and flipbook.json in the project, set `sheet` and `info`, call play().
## The node's origin is where the player stands.
class_name SlashFlipbook
extends MeshInstance3D

signal finished

@export var sheet: Texture2D
@export_file("*.json") var info: String
@export var brightness := 1.0
@export var speed := 1.0
@export var autoplay := true
@export var loop := false

var _book: Dictionary
var _age := -1.0

func _ready() -> void:
	_book = JSON.parse_string(FileAccess.get_file_as_string(info))
	var quad := QuadMesh.new()
	quad.size = Vector2(_book.metres[0], _book.metres[1])
	# shift the picture so that the player's foot lies on the origin
	quad.center_offset = Vector3((0.5 - _book.player[0]) * quad.size.x, (_book.player[1] - 0.5) * quad.size.y, 0.0)
	mesh = quad
	var mat := ShaderMaterial.new()
	mat.shader = preload("slash_flipbook.gdshader")
	mat.set_shader_parameter("sheet", sheet)
	mat.set_shader_parameter("grid", Vector2i(int(_book.columns), int(_book.rows)))
	mat.set_shader_parameter("brightness", brightness)
	mat.set_shader_parameter("pull", 0.6 * quad.size.y)
	material_override = mat
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	visible = false
	if autoplay:
		play()

func play() -> void:
	_age = 0.0
	_show(0)
	visible = true

func _process(delta: float) -> void:
	if _age < 0.0:
		return
	_age += delta * speed
	var frame := int(_age * _book.fps)
	if frame < int(_book.frames):
		_show(frame)
	elif loop:
		play()
	else:
		_age = -1.0
		visible = false
		finished.emit()

func _show(frame: int) -> void:
	(material_override as ShaderMaterial).set_shader_parameter("frame", frame)
