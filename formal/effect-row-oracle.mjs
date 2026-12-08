// Independent finite reference: 3 functions, all directed graphs, two distinct effect bits.
// Fixed point by synchronous iteration versus reflexive transitive closure.
// Run: node formal/effect-row-oracle.mjs
// Assumes complete closed call facts; not a source checker or compiled guest test.
function effectAudit(){
 const count=3, all=7;let graphs=0,cases=0,rowChecks=0,mutants={directOnly:0,onePass:0,entryOnly:0,reverseDirection:0};
 for(let mask=0;mask<512;mask++){
  graphs++;
  const edges=Array.from({length:count},(_,i)=>Array.from({length:count},(_,j)=>Boolean(mask&(1<<(i*count+j)))));
  const closure=edges.map((r,i)=>r.map((v,j)=>v||i===j));
  for(let k=0;k<count;k++)for(let i=0;i<count;i++)for(let j=0;j<count;j++)closure[i][j] ||= closure[i][k]&&closure[k][j];
  for(let seeds=0;seeds<64;seeds++){
   const direct=Array.from({length:count},(_,i)=>(seeds>>(2*i))&3);
   const expected=closure.map(row=>row.reduce((v,r,j)=>v|(r?direct[j]:0),0));
   const propagate=(reverse=false,once=false)=>{
    let rows=direct.slice(),changed=true;
    while(changed){changed=false;const next=rows.slice();
     for(let i=0;i<count;i++)for(let j=0;j<count;j++)if(reverse?edges[j][i]:edges[i][j])next[i]|=rows[j];
     changed=next.some((v,i)=>v!==rows[i]);rows=next;if(once)break;
    }return rows;
   };
   const actual=propagate();if(actual.some((v,i)=>v!==expected[i]))throw Error("fixed point mismatch");
   rowChecks+=count;
   const one=propagate(false,true),rev=propagate(true);
   for(let allowed=0;allowed<64;allowed++){
    const bounds=Array.from({length:count},(_,i)=>(allowed>>(2*i))&3);
    const admits=r=>r.every((v,i)=>(v&~bounds[i])===0);
    const oracle=expected.every((v,i)=>(v&~bounds[i])===0);
    if(admits(actual)!==oracle)throw Error("admission mismatch");
    if(admits(direct)!==oracle)mutants.directOnly++;
    if(admits(one)!==oracle)mutants.onePass++;
    if(((actual[0]&~bounds[0])===0)!==oracle)mutants.entryOnly++;
    if(admits(rev)!==oracle)mutants.reverseDirection++;
    cases++;
   }
  }
 }
 if(Object.values(mutants).some(n=>n===0))throw Error("surviving mutation");
 return {graphs,cases,rowChecks,mutants};
}
console.log(JSON.stringify(effectAudit()));
