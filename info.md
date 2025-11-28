## Assignment Overview

Build a full-stack web application that demonstrates real-time data streaming using WebSockets, with dynamic graph visualization and containerized deployment.

---

## Technical Requirements

### 1. Frontend Development

**Framework Choice** (select one):
- VueJS
- ReactJS
- Angular

**Component Architecture**:
- **Component 1: Input Form**
  - Three input fields:
    - `start_val` (number)
    - `end_val` (number)
    - `increment_val` (number)
  - Submit button to POST data to backend
  - Input validation

- **Component 2: Graph Visualization**
  - Real-time graph that updates as data streams in
  - **Preferred Library**: D3.js
  - **Axes Configuration**:
    - X-axis: Time (timestamp of data reception)
    - Y-axis: Numeric value from the stream

**WebSocket Integration**:
- Establish WebSocket connection to backend
- Receive streaming data in real-time
- Update graph dynamically as each data point arrives

---

### 2. Backend Development

**Technology**: Any backend framework/language (Node.js, Python, Java, etc.)

**Core Functionality**:

**API Endpoint** (REST):
- Accept POST request with three parameters:
  - `start_val`
  - `end_val`
  - `increment_val`

**Data Generation Logic**:
```
Example Input:
  start_val = 10
  end_val = 50
  increment_val = 10

Generated Array:
  [10, 20, 30, 40, 50]
```

**WebSocket Streaming**:
- Stream the generated array to the frontend
- Send one value at a time with a configurable time interval between transmissions
- Interval should be non-zero (e.g., 500ms, 1s, 2s)

**Database Integration**:
- Store all streamed data points in a database
- Database choice: Any (PostgreSQL, MongoDB, MySQL, SQLite, etc.)
- Schema should include at minimum:
  - Value
  - Timestamp
  - Session/Request identifier (optional)

---

### 3. Deployment

**Containerization**:
- Package the entire application (frontend + backend + database) in Docker
- Provide:
  - `Dockerfile(s)`
  - `docker-compose.yml` (if using multiple containers)
  
**Requirements**:
- Application should be runnable with a single command (e.g., `docker-compose up`)
- All dependencies should be containerized
- Proper port mapping and networking between services

---

## Functional Flow

```
┌─────────────────────────────────────────────────────────────┐
│ 1. User enters values in Input Component                   │
│    - start_val: 10                                          │
│    - end_val: 50                                            │
│    - increment_val: 10                                      │
└────────────────┬────────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────────────────┐
│ 2. Frontend POSTs data to Backend REST API                 │
└────────────────┬────────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────────────────┐
│ 3. Backend generates array: [10, 20, 30, 40, 50]          │
└────────────────┬────────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────────────────┐
│ 4. Backend streams values via WebSocket (with interval)    │
│    t=0s:   10  →  Database + WebSocket                     │
│    t=1s:   20  →  Database + WebSocket                     │
│    t=2s:   30  →  Database + WebSocket                     │
│    t=3s:   40  →  Database + WebSocket                     │
│    t=4s:   50  →  Database + WebSocket                     │
└────────────────┬────────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────────────────┐
│ 5. Frontend receives data via WebSocket                    │
│    - Graph Component updates in real-time                  │
│    - Each point plotted as it arrives                      │
└─────────────────────────────────────────────────────────────┘
```