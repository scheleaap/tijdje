# 3. Context and Scope

<!-- Detail level: LEAN -->

This section describes the boundary between the system and its environment, as currently implemented.

## 3.1 Business Context

Tijdje is a single-user terminal application. Its only external actor is the user, who records periods of working time.

### Context Diagram

```mermaid
flowchart LR
    user(["User<br/><small>Consultant who tracks their own working time</small>"])
    tijdje["Tijdje<br/><small>Terminal application for tracking working time</small>"]
    user -- Uses --> tijdje
```

### External Interfaces

| Interface ID | Partner | What Goes In (to system) | What Goes Out (from system) |
|--------------|---------|--------------------------|-----------------------------|
| IF-01 | User | Periods | Worked time and balances |
