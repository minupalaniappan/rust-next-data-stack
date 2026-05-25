create table if not exists analytics_events (
  message String
)
engine = MergeTree
order by tuple();
