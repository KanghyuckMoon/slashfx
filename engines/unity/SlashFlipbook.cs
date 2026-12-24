using UnityEngine;

/// Plays a slashfx flipbook on a quad that faces the camera.
/// Import flipbook.png and flipbook.json, assign both, press play or call Play().
/// The object's position is where the player stands.
[RequireComponent(typeof(MeshFilter), typeof(MeshRenderer))]
public class SlashFlipbook : MonoBehaviour
{
    public Texture2D sheet;
    public TextAsset info;
    public Shader shader;
    public float brightness = 1f;
    public float speed = 1f;
    public bool playOnStart = true;
    public bool loop;

    [System.Serializable]
    class Book { public int columns, rows, frames; public float fps; public float[] metres, player; }

    Book book;
    Material material;
    Mesh mesh;
    MeshRenderer view;
    float age = -1f;

    void Awake()
    {
        book = JsonUtility.FromJson<Book>(info.text);
        float w = book.metres[0], h = book.metres[1];
        // shift the picture so that the player's foot lies on the origin
        float x = -book.player[0] * w, y = -(1f - book.player[1]) * h;
        mesh = new Mesh
        {
            vertices = new[] { new Vector3(x, y), new Vector3(x + w, y), new Vector3(x + w, y + h), new Vector3(x, y + h) },
            uv = new[] { new Vector2(0, 0), new Vector2(1, 0), new Vector2(1, 1), new Vector2(0, 1) },
            triangles = new[] { 0, 2, 1, 0, 3, 2 }
        };
        // it turns towards the camera, so give it bounds that hold in every direction
        float reach = 2f * Mathf.Max(w, h);
        mesh.bounds = new Bounds(Vector3.zero, Vector3.one * reach);
        GetComponent<MeshFilter>().sharedMesh = mesh;
        material = new Material(shader != null ? shader : Shader.Find("slashfx/Flipbook")) { mainTexture = sheet };
        material.SetVector("_Grid", new Vector4(book.columns, book.rows));
        material.SetFloat("_Brightness", brightness);
        material.SetFloat("_Pull", 0.6f * h);
        view = GetComponent<MeshRenderer>();
        view.sharedMaterial = material;
        view.shadowCastingMode = UnityEngine.Rendering.ShadowCastingMode.Off;
        view.enabled = false;
    }

    void Start() { if (playOnStart) Play(); }

    public void Play() { age = 0f; Show(0); view.enabled = true; }

    void LateUpdate()
    {
        if (age < 0f) return;
        if (Camera.main != null) transform.rotation = Camera.main.transform.rotation;
        age += Time.deltaTime * speed;
        int frame = (int)(age * book.fps);
        if (frame < book.frames) Show(frame);
        else if (loop) Play();
        else { age = -1f; view.enabled = false; }
    }

    void Show(int frame) { material.SetFloat("_Frame", frame); }

    void OnDestroy() { Destroy(material); Destroy(mesh); }
}
