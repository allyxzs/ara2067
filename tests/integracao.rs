use ara2067::*;
#[test] fn port(){assert_eq!(PORT,20670);}
#[test] fn demo_score(){assert_eq!(demo().score,37.1);}
#[test] fn demo_band(){assert_eq!(demo().band,"low");}
#[test] fn clamp(){let v:Vec<_>=DIMS.iter().map(|d|(d.key.to_string(),99.0)).collect(); assert!(assess(&v).score<=100.0);}
#[test] fn risk_inversion(){let hi:Vec<_>=DIMS.iter().map(|d|(d.key.to_string(),5.0)).collect(); let lo:Vec<_>=DIMS.iter().map(|d|(d.key.to_string(),if d.risk{0.0}else{5.0})).collect(); assert!(assess(&lo).score>assess(&hi).score);}
#[test] fn drivers_recs(){let r=demo(); assert_eq!((r.drivers.len(),r.recommendations.len()),(3,3));}
#[test] fn demo_text_honest(){assert!(demo_text().contains("fictional"));}
#[test] fn grafico_det(){assert_eq!(grafico(),grafico()); assert!(grafico().contains("#38bdf8"));}
#[test] fn i18n_keys(){for k in ["subtitle", "slogan", "inputs", "demo", "assess", "result", "score", "drivers", "actions", "note", "footer", "ready", "error", "risk", "title", "dim_sentience_evidence", "rec_sentience_evidence", "dim_autonomy", "rec_autonomy", "dim_social_role", "rec_social_role", "dim_vulnerability", "rec_vulnerability", "dim_human_control", "rec_human_control", "dim_legal_precedent", "rec_legal_precedent", "rec_maintain", "band_low", "band_mid", "band_high"] {assert_eq!(PAGE.matches(&format!("\"{}\":",k)).count(),3,"{}",k);}}
#[test] fn selector_storage(){for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","||\"en\""]{assert!(PAGE.contains(s),"{}",s);}}
#[test] fn readmes(){for f in ["README.md","README.pt-BR.md","README.es.md"]{let s=std::fs::read_to_string(format!("{}/{}",env!("CARGO_MANIFEST_DIR"),f)).unwrap(); assert!(s.contains("README.pt-BR.md")&&s.contains("README.es.md"));}}
#[test] fn json_extract(){let r=assess_from_json("{\"values\":{\"sentience_evidence\":5}}"); assert!(r.score>demo().score);}
