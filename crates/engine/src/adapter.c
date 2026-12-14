#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <rime_api.h>

// This translation unit binds the versioned RimeApi table to the exact SDK header.
static RimeApi* api;
void sy_start(const char *shared, const char *user) {
  RIME_STRUCT(RimeTraits, t);
  t.shared_data_dir=shared; t.user_data_dir=user;
  t.distribution_name="Plume IME"; t.distribution_code_name="suyan";
  t.distribution_version=SUYAN_VERSION; t.app_name="rime.suyan";
  t.min_log_level=2; t.log_dir="";
  api=rime_get_api(); api->setup(&t); api->initialize(&t);
}
void sy_stop(void){ api->finalize(); }
uintptr_t sy_new(int fuzzy,int learn){
  uintptr_t id=api->create_session();
  if (!id) return 0;
  static const char* const schemas[] = {
    "suyan", "suyan_fuzzy_1", "suyan_fuzzy_2", "suyan_fuzzy_3",
    "suyan_fuzzy_4", "suyan_fuzzy_5", "suyan_fuzzy_6", "suyan_fuzzy"
  };
  if (fuzzy < 0 || fuzzy > 7) {api->destroy_session(id);return 0;}
  char schema[48];
  snprintf(schema,sizeof(schema),"%s%s",schemas[fuzzy],learn?"":"_readonly");
  if (!api->select_schema(id, schema)) {api->destroy_session(id);return 0;}
  return id;
}
void sy_free(uintptr_t id){api->destroy_session(id);}
int sy_key(uintptr_t id,int code){return api->process_key(id,code,0);}
void sy_clear(uintptr_t id){api->clear_composition(id);}
int sy_set_input(uintptr_t id, const char* input){
  api->clear_composition(id);
  return api->set_input(id, input);
}
const char *sy_raw(uintptr_t id){return api->get_input(id);}
int sy_pick(uintptr_t id,int pos){return api->select_candidate(id,pos);}
void sy_snapshot(uintptr_t id,int from,int count,void *ctx,
                 void (*receive)(void*,int,const char*,int)) {
  RIME_STRUCT(RimeCommit,c);
  if(api->get_commit(id,&c)){receive(ctx,0,c.text,0);api->free_commit(&c);}
  int used_menu=0;
  RIME_STRUCT(RimeContext,x);
  if(api->get_context(id,&x)){
    receive(ctx,1,x.composition.preedit,x.composition.cursor_pos);
    if(from==0 && x.menu.page_no==0 && (x.menu.num_candidates==0 || x.menu.candidates)){
      if(x.menu.num_candidates>=count || x.menu.is_last_page){
        int n=x.menu.num_candidates<count?x.menu.num_candidates:count;
        for(int i=0;i<n;i++) receive(ctx,2,x.menu.candidates[i].text,0);
        used_menu=1;
      }else if(x.menu.num_candidates==count-1 && !x.menu.is_last_page){
        for(int i=0;i<x.menu.num_candidates;i++) receive(ctx,2,x.menu.candidates[i].text,0);
        receive(ctx,3,"",1);
        used_menu=1;
      }
    }
    api->free_context(&x);
  }
  if(!used_menu){
    RimeCandidateListIterator it={0};
    if(api->candidate_list_from_index(id,&it,from)){
      while(count-->0 && api->candidate_list_next(&it)) receive(ctx,2,it.candidate.text,0);
      api->candidate_list_end(&it);
    }
  }
}
