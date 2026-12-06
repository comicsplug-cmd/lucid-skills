# Lifecycle, Persistence, and Background Work

## Coroutine scopes

| Scope | Lifetime | Use |
|---|---|---|
| `viewModelScope` | Until the ViewModel is cleared | Screen work; survives rotation |
| `lifecycleScope` | Until the lifecycle is destroyed | UI-tied work only |
| `repeatOnLifecycle(STARTED)` | While started | Collecting flows for UI |
| Application scope (injected) | Process | Work that must outlive any screen — with a stated reason |
| `GlobalScope` | Process, unmanaged | Never |

Rules:

- Work that must survive rotation belongs in the ViewModel, not the composable.
- A flow collected with `collectAsState` keeps running when the app is backgrounded; use
  `collectAsStateWithLifecycle`.
- `Dispatchers.IO` for disk and network, `Dispatchers.Default` for CPU, `Main` only for UI updates.
- `withContext` for a single switch; do not launch a coroutine just to change dispatcher.

## Lifecycle bugs and their causes

| Symptom | Cause | Fix |
|---|---|---|
| Data reloads on every rotation | Fetch launched in the composable | Move to `viewModelScope` in `init` |
| Collector fires twice | Two collectors, or a non-lifecycle collector | One collector via `collectAsStateWithLifecycle` |
| Listener leaks after leaving | No `DisposableEffect` cleanup | Register/unregister in `DisposableEffect` |
| Work stops when the screen closes | `viewModelScope` used for a long task | `WorkManager` |
| Crash on a stopped flow | Collecting with `collectAsState` on a `SharedFlow` with no replay | Use lifecycle-aware collection |

## Room

```kotlin
@Entity(tableName = "note")
data class NoteEntity(
    @PrimaryKey val id: String,
    val body: String,
    val updatedAt: Long,
)

@Dao
interface NoteDao {
    @Query("SELECT * FROM note ORDER BY updatedAt DESC")
    fun observeAll(): Flow<List<NoteEntity>>

    @Upsert
    suspend fun upsert(note: NoteEntity)
}
```

- **Return `Flow` for observed queries**, `suspend` for one-shot reads and writes.
- **Indices on every column used in `WHERE` or `ORDER BY`** at scale (`database` owns the reasoning).
- **Export the schema** (`room.schemaLocation`) so migrations can be tested and reviewed.
- **Every schema change gets a migration plus a `MigrationTestHelper` test.** No exceptions.
- **`fallbackToDestructiveMigration` only in debug**, guarded so it cannot reach a release build.
- **Do not put a `Flow` inside a transaction** expecting it to emit; transactions complete.

## WorkManager

Use when work must survive process death, needs constraints, or must be retried with backoff.

```kotlin
val request = OneTimeWorkRequestBuilder<SyncWorker>()
    .setConstraints(
        Constraints.Builder()
            .setRequiredNetworkType(NetworkType.CONNECTED)
            .setRequiresBatteryNotLow(true)
            .build()
    )
    .setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30, TimeUnit.SECONDS)
    .build()

WorkManager.getInstance(context)
    .enqueueUniqueWork("sync", ExistingWorkPolicy.KEEP, request)
```

- **Unique work with an explicit policy** (`KEEP`, `REPLACE`, `APPEND`). Without it, a user tapping
  twice queues two syncs.
- **Idempotent workers.** A worker can be retried after a partial run; design for it.
- **Expedited work** only for user-visible, short tasks; it has a quota.
- **Result correctly**: `Result.retry()` for transient failures, `Result.failure()` for permanent ones.
  Returning `failure` for a network blip drops the work forever.

## Startup performance

1. **Measure with Macrobenchmark**, not with a stopwatch and a feeling.
2. **Defer initialization** off the critical path: use AndroidX Startup or lazy singletons. A blocking
   SDK init on the main thread is the usual culprit.
3. **Baseline Profiles** for the startup and scroll paths — often the largest single win.
4. **Avoid reflection-heavy DI at startup**; wire the graph lazily.
5. **Check StrictMode in debug** for disk and network on the main thread.

Claims about milliseconds require a benchmark result. Without one, the change is unverified.
