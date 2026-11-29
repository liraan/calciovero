// Mini runtime statico per le tavole .dc.html: solo per fare le schermate.
(function(){
window.DCLogic = class { constructor(p){ this.props=p||{}; this.state={}; }
  setState(o){ if(typeof o==='function') o=o(this.state); Object.assign(this.state,o||{}); if(window.__dcRender) window.__dcRender(); } };
function get(scope, path){ path=path.trim(); if(path==='true')return true; if(path==='false')return false; if(/^-?\d+(\.\d+)?$/.test(path))return +path;
  let v=scope; for(const k of path.split('.')){ if(v==null) return undefined; v=v[k]; } return v; }
function css(o){ if(typeof o!=='object'||!o) return o; return Object.entries(o).map(([k,v])=>k.replace(/[A-Z]/g,m=>'-'+m.toLowerCase())+':'+(typeof v==='number'&&!/opacity|z-index|flex|weight|line-height|order/.test(k.replace(/[A-Z]/g,m=>'-'+m.toLowerCase()))?v+'px':v)).join(';'); }
function interp(str, scope, attr){ const whole=str.match(/^\{\{([^}]*)\}\}$/);
  if(whole){ const v=get(scope,whole[1]); if(typeof v==='function') return null; if(attr==='style') return css(v); if(v===false||v==null) return attr?null:''; return typeof v==='object'?(attr?css(v):''):String(v); }
  return str.replace(/\{\{([^}]*)\}\}/g,(_,e)=>{ const v=get(scope,e); return v==null||typeof v==='function'?'':(typeof v==='object'?css(v):String(v)); }); }
function walk(node, scope, out){
  if(node.nodeType===3){ out.appendChild(document.createTextNode(interp(node.nodeValue,scope))); return; }
  if(node.nodeType!==1) return;
  const tag=node.tagName.toLowerCase();
  if(tag==='helmet') return;
  if(tag==='sc-if'){ const v=get(scope,(node.getAttribute('value')||'').replace(/[{}]/g,'')); if(v && !(Array.isArray(v)&&!v.length)) for(const c of node.childNodes) walk(c,scope,out); return; }
  if(tag==='sc-for'){ const list=get(scope,(node.getAttribute('list')||'').replace(/[{}]/g,''))||[]; const as=node.getAttribute('as')||'item';
    (Array.isArray(list)?list:[]).forEach((it,i)=>{ const s=Object.create(scope); s[as]=it; s[as+'Index']=i; for(const c of node.childNodes) walk(c,s,out); }); return; }
  const el = node.namespaceURI && node.namespaceURI!=='http://www.w3.org/1999/xhtml' ? document.createElementNS(node.namespaceURI, node.tagName) : document.createElement(node.tagName);
  for(const a of node.attributes){ if(/^on/i.test(a.name)||a.name.startsWith('hint-')||a.name==='ref') continue; const v=interp(a.value,scope,a.name); if(v!=null) el.setAttribute(a.name,v); }
  for(const c of (tag==='template'?node.content.childNodes:node.childNodes)) walk(c,scope,el);
  out.appendChild(el);
}
window.addEventListener('DOMContentLoaded',()=>{
  const x=document.querySelector('x-dc'); const sc=document.querySelector('script[type="text/x-dc"]');
  const helmet=x.querySelector('helmet'); if(helmet) for(const c of [...helmet.childNodes]) document.head.appendChild(c);
  const props=JSON.parse(sc.getAttribute('data-props')||'{}');
  let comp=null; try{ const K=(new Function('DCLogic',sc.textContent+';return Component;'))(window.DCLogic); comp=new K(props); }catch(e){ console.error('ctor',e); }
  const tpl=x.cloneNode(true); const root=document.createElement('div'); x.replaceWith(root);
  window.__dcRender=()=>{ let vals={}; try{ vals=comp&&comp.renderVals?comp.renderVals():{}; }catch(e){ console.error('render',e); }
    const scope=Object.assign({},props,comp?comp.state:{},vals); root.innerHTML=''; for(const c of tpl.childNodes) walk(c,scope,root); };
  window.__dcRender(); window.__dcComp=comp;
  try{ comp&&comp.componentDidMount&&comp.componentDidMount(); }catch(e){}
  document.body.dataset.ready='1';
});
})();
