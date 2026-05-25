create table if not exists events (
  id bigserial primary key,
  message text not null,
  created_at timestamptz not null default now()
);
