# 3. Context and Scope

<!-- Detail level: LEAN -->

This section describes the boundary between the system and its environment, as currently implemented.

## 3.1 Business Context

Tijdje is a single-user terminal application. The user records periods of working time in it; Tijdje syncs the worked time on a project to Moco, the employer's time-tracking system.

### Context Diagram

```mermaid
flowchart LR
    user(["User<br/><small>Consultant who tracks their own working time</small>"])
    tijdje["Tijdje<br/><small>Terminal application for tracking working time</small>"]
    moco["Moco<br/><small>Employer's time-tracking system</small>"]
    user -- Uses --> tijdje
    tijdje -- "Activities to create, update or delete" --> moco
    moco -- "Booked activities" --> tijdje
```

### External Interfaces

| Interface ID | Partner | What Goes In (to system) | What Goes Out (from system) |
|--------------|---------|--------------------------|-----------------------------|
| IF-01 | User | Periods | Worked time and balances |
| IF-02 | Moco | Booked activities on the synced project's task (ID, date, duration) | Activities to create, update or delete (date, duration) |

Moco's billing, absences and presences are outside the system: Tijdje only reads and writes the user's activities on one task.

## 3.2 Technical Context

Only IF-02 uses a technology that is not obvious from the business context.

| Interface ID | Technology | Protocol | Format | Endpoint / Port | Authentication |
|--------------|------------|----------|--------|-----------------|----------------|
| IF-02 | Moco REST API v1 | HTTPS | JSON | `https://{account}.mocoapp.com/api/v1` | User API key and account from `moco.api_key` and `moco.account` in the config file `$XDG_CONFIG_HOME/tijdje/config.yaml` (default `~/.config/tijdje/config.yaml`, mode `600`) |
