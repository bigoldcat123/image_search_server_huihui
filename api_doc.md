# Image Search Server API Documentation

Image embedding and similarity search API using Qdrant vector database and FastEmbed.

**Base URL:** `http://localhost:8080/image`

---

## Response Format

All endpoints return a standard response wrapper:

```json
{
  "code": 200,
  "message": "success",
  "data": <payload>
}
```

| Field | Type | Description |
|-------|------|-------------|
| `code` | integer | `200` for success, `500` for error |
| `message` | string | `"success"` or error description |
| `data` | T \| null | Response payload |

---

## Type Definitions

```typescript
// Standard response wrapper
interface R<T> {
  code: number;
  message: string;
  data: T | null;
}

// Image stored in database
interface ImageInfo {
  id: string;        // UUID
  cal: number;      // Calorie value
  vector: number[]; // Embedding vector (512 dimensions)
}
```

---

## Endpoints

### `GET /image`

Health check endpoint.

**Response (200):**
```json
{
  "code": 200,
  "message": "success",
  "data": "get image"
}
```

---

### `POST /image/insert`

Insert an image with calorie data into the vector database.

**Content-Type:** `multipart/form-data`

**Form Fields:**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `image` | file | Yes | Image file (PNG, JPG, etc.) |
| `cal` | integer | Yes | Calorie value |

**Example (curl):**
```bash
curl -X POST http://localhost:8080/image/insert \
  -F "image=@/path/to/food.jpg" \
  -F "cal=250"
```

**Response (200):**
```json
{
  "code": 200,
  "message": "success",
  "data": null
}
```

**Response (500):** Image processing or database insertion failed.

---

### `POST /image`

Search for similar images by image query. Returns the calorie value of the most similar image.

**Content-Type:** `multipart/form-data`

**Form Fields:**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `image` | file | Yes | Query image file |

**Example (curl):**
```bash
curl -X POST http://localhost:8080/image \
  -F "image=@/path/to/query.jpg"
```

**Response (200):** Returns the calorie value of the most similar image.
```json
{
  "code": 200,
  "message": "success",
  "data": 250
}
```

**Response (500):** Embedding or search failed.

---

## Error Handling

Errors return code `500` with a message describing the issue:

```json
{
  "code": 500,
  "message": "error description here",
  "data": null
}
```

---

## Technical Details

- **Vector Dimension:** 512
- **Distance Metric:** Cosine similarity
- **Collection Name:** `jasiljdlisa`
- **Vector Database:** Qdrant (running on `http://localhost:6334`)
- **Embedding Model:** FastEmbed ImageEmbedding
