-- One-time setup for Virelai in-app “Delete account”.
-- Run in Supabase Dashboard → SQL Editor → New query → Run.
--
-- Why: Auth API does not allow self-delete with the publishable key.
-- This SECURITY DEFINER RPC deletes only auth.uid() (the caller).

create or replace function public.delete_own_account()
returns void
language plpgsql
security definer
set search_path = auth, public
as $$
declare
  uid uuid := auth.uid();
begin
  if uid is null then
    raise exception 'not authenticated';
  end if;
  delete from auth.users where id = uid;
end;
$$;

revoke all on function public.delete_own_account() from public;
grant execute on function public.delete_own_account() to authenticated;
grant execute on function public.delete_own_account() to anon;
