/* Shared by the standalone browser view and its Rust-parity checks. */
(function () {
  'use strict';
  const distances = {Close: 25, Medium: 100, Long: 300};
  const defaults = () => ({reach:'Medium',class:'All classes',accessories:false,hp:100,weights:[40,40,20],references:true,prices:{}});
  const tierLabel = tier => ['S','A','B','C','D'][tier] || 'ND';
  const compare = (a,b) => a<b ? -1 : a>b ? 1 : 0;
  function costPosition(row, peer) {
    const delta = row.known_cost-peer.known_cost;
    const positive = Object.keys(row.unknown).some(key => row.unknown[key].quantity > (peer.unknown[key]?.quantity || 0));
    const negative = Object.keys(peer.unknown).some(key => peer.unknown[key].quantity > (row.unknown[key]?.quantity || 0));
    const lower = negative ? -Infinity : delta;
    const upper = positive ? Infinity : delta;
    if (lower > 1e-9) return [1,1];
    if (upper < -1e-9) return [0,0];
    if (Math.abs(lower)<1e-9 && Math.abs(upper)<1e-9) return [.5,.5];
    return [lower>=-1e-9 ? .5 : 0,upper<=1e-9 ? .5 : 1];
  }
  function rank(rows, settings, revision) {
    const weights=settings.weights.map(value=>Math.max(0,Math.min(100,value)));
    const entries=rows.filter(row=>row.distance===distances[settings.reach] && (settings.class==='All classes'||row.class===settings.class)).map(row=>{
      const key=revision+'/'+row.id.toLowerCase();
      const custom=settings.prices[key];
      let price=null,origin='Price unavailable';
      if(Number.isFinite(custom)&&custom>=0){price=custom;origin='My price';}
      else if(row.source_price!==null){price=row.source_price;origin='Source price';}
      else if(settings.references&&row.reference_price!==null){price=row.reference_price;origin='Player reference · build unverified';}
      const build=settings.accessories?row.build:null;
      const unknown=structuredClone(build?.unknown||{});
      if(price===null)unknown['weapon/'+row.id]={name:row.name,quantity:1};
      const ttk=Number.isFinite(row.damage)&&row.damage>0&&Number.isFinite(row.rpm)&&row.rpm>0 ?
        (Math.max(1,Math.ceil(settings.hp/row.damage-1e-12))-1)*60/row.rpm : null;
      return {candidate:row,ttk,recoil:settings.accessories?(build?.recoil??null):row.recoil,
        weapon_price:price,price_origin:origin,known_cost:(price??0)+(build?.known_cost||0),unknown,
        low:null,high:null,reason:null,score_low:0,score_high:0};
    });
    const preliminary=entries.filter(e=>(!settings.accessories||e.candidate.build!==null)&&(weights[0]===0||e.ttk!==null)&&(weights[2]===0||e.weapon_price!==null));
    const partial=settings.class!=='All classes'&&weights[1]>0&&preliminary.some(e=>e.recoil===null);
    if(partial)weights[1]=0;
    const total=weights.reduce((a,b)=>a+b,0);
    const error=total===0?'Set a weight for at least one available metric.':null;
    for(const e of entries){
      if(settings.accessories&&e.candidate.build===null)e.reason=e.candidate.build_error||'Setup is not ready.';
      else if(weights[0]>0&&e.ttk===null)e.reason=e.candidate.rpm===null?'RPM is not published.':'Damage/falloff baseline is unsupported at this distance.';
      else if(weights[1]>0&&e.recoil===null)e.reason='Ten-shot recoil pattern is unavailable.';
      else if(weights[2]>0&&e.weapon_price===null)e.reason='Weapon price is unknown. Enter a price to include it.';
      else if(total===0)e.reason=error;
    }
    const valid=entries.filter(e=>e.reason===null);
    if(valid.length<2){for(const e of valid)e.reason='At least two comparable weapons are required.';}
    else {
      const denominator=valid.length-1;
      for(const row of valid){
        let fixed=0,lowCost=0,highCost=0;
        for(const peer of valid){
          if(peer===row)continue;
          for(let metric=0;metric<2;metric++){
            if(weights[metric]===0)continue;
            const key=metric===0?'ttk':'recoil',value=row[key],other=peer[key];
            fixed+=weights[metric]/total*(other<value-1e-9?1:Math.abs(other-value)<1e-9?.5:0);
          }
          const [low,high]=costPosition(row,peer);lowCost+=low;highCost+=high;
        }
        row.score_low=(fixed+weights[2]/total*lowCost)/denominator;
        row.score_high=(fixed+weights[2]/total*highCost)/denominator;
      }
      for(const row of valid){
        const min=valid.filter(p=>p!==row&&p.score_high<row.score_low-1e-9).length;
        const max=valid.filter(p=>p!==row&&p.score_low<row.score_high-1e-9).length;
        row.low=Math.min(4,Math.floor(5*min/valid.length));row.high=Math.min(4,Math.floor(5*max/valid.length));
      }
    }
    entries.sort((a,b)=>compare(a.low??9,b.low??9)||compare(a.high??-1,b.high??-1)||compare(a.score_low,b.score_low)||compare(a.candidate.name,b.candidate.name));
    return {entries,partial,error};
  }
  function tier(entry){return entry.low===null?'ND':entry.low===entry.high?tierLabel(entry.low):tierLabel(entry.low)+'–'+tierLabel(entry.high);}
  const api={defaults,rank,tier,tierLabel};
  globalThis.WardogTiers=api;
  if(typeof module==='object'&&module.exports)module.exports=api;
})();
