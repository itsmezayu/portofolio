-- Keep one dense order across all Studio projects, including drafts.
lock table public.projects in share row exclusive mode;

with ranked as (
  select id, row_number() over (order by sort_order, created_at desc, id)::integer as position
  from public.projects
)
update public.projects as project
set sort_order = ranked.position
from ranked
where ranked.id = project.id and project.sort_order <> ranked.position;

-- Allow positions to overlap only while rows are being shifted in this transaction.
alter table public.projects
  add constraint projects_position_positive check (sort_order >= 1),
  add constraint projects_position_unique unique (sort_order) deferrable initially deferred;

create function public.maintain_project_order() returns trigger
language plpgsql security invoker set search_path = ''
as $$
declare
  total integer;
begin
  -- Serialize changes to this one list, including concurrent inserts.
  perform pg_advisory_xact_lock('public.projects'::regclass::integer, 1);
  if tg_op = 'DELETE' then
    update public.projects set sort_order = sort_order - 1
      where sort_order > old.sort_order;
    return old;
  end if;

  select count(*) into total from public.projects;
  if tg_op = 'INSERT' then
    -- Older clients use zero for an unspecified position.
    new.sort_order := case when new.sort_order > 0 then least(new.sort_order, total + 1)
                           else total + 1 end;
    update public.projects set sort_order = sort_order + 1
      where sort_order >= new.sort_order;
  else
    new.sort_order := greatest(1, least(new.sort_order, total));
    if new.sort_order < old.sort_order then
      update public.projects set sort_order = sort_order + 1
        where sort_order >= new.sort_order and sort_order < old.sort_order;
    elsif new.sort_order > old.sort_order then
      update public.projects set sort_order = sort_order - 1
        where sort_order > old.sort_order and sort_order <= new.sort_order;
    end if;
  end if;
  return new;
end;
$$;

revoke execute on function public.maintain_project_order() from public, anon, authenticated;

-- Sibling updates must not initiate more moves.
create trigger projects_maintain_order
before insert or update of sort_order or delete on public.projects
for each row when (pg_trigger_depth() = 0)
execute function public.maintain_project_order();
