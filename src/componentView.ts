import * as THREE from 'three';
export type ComponentGroup={id:string;label:string;meshes:THREE.Mesh[]};
export type Pose={mesh:THREE.Mesh;original:THREE.Matrix4;direction:THREE.Vector3};
export function groupsFor(root:THREE.Object3D):ComponentGroup[]{
 const map=new Map<string,ComponentGroup>();
 root.traverse(o=>{if(!(o instanceof THREE.Mesh))return;
 const owners:Array<string>=Array.isArray(o.userData.owners)?o.userData.owners:[];
 const label=owners.length?owners.join(' / '):o.name||'Sin identificar';
 const id=owners.length?'part:'+JSON.stringify(owners):'mesh:'+label;
 let g=map.get(id);if(!g){g={id,label,meshes:[]};map.set(id,g)}g.meshes.push(o)});
 return [...map.values()].sort((a,b)=>a.label.localeCompare(b.label));
}
export function capturePoses(root:THREE.Object3D,groups:ComponentGroup[]):{poses:Pose[];scale:number}{
 root.updateMatrixWorld(true);
 const box=new THREE.Box3().setFromObject(root);
 const center=box.getCenter(new THREE.Vector3());
 const scale=Math.max(box.getSize(new THREE.Vector3()).length()*.35,.01);
 const poses:Pose[]=[];
 groups.forEach((g,i)=>{
 const bounds=new THREE.Box3();for(const mesh of g.meshes)bounds.union(new THREE.Box3().setFromObject(mesh));
 const direction=bounds.getCenter(new THREE.Vector3()).sub(center);
 if(direction.lengthSq()<1e-10){const angle=i*2.399963;direction.set(Math.cos(angle),.3,Math.sin(angle))}
 direction.normalize();
 for(const mesh of g.meshes){mesh.updateMatrixWorld(true);if(mesh.matrixAutoUpdate)mesh.updateMatrix();poses.push({mesh,original:mesh.matrix.clone(),direction:direction.clone()})}
 });
 return {poses,scale};
}
export function applyExplosion(poses:Pose[],scale:number,value:number){
 const fraction=Number.isFinite(value)?Math.max(0,Math.min(100,value))/100:0;
 for(const {mesh,original,direction} of poses){
 mesh.matrixAutoUpdate=false;
 mesh.matrix.copy(original);
 if(fraction&&mesh.parent){
 const inverse=mesh.parent.matrixWorld.clone().invert();
 const offset=direction.clone().multiplyScalar(scale*fraction);
 const local=offset.clone().applyMatrix4(inverse).sub(new THREE.Vector3().applyMatrix4(inverse));
 mesh.matrix.elements[12]+=local.x;mesh.matrix.elements[13]+=local.y;mesh.matrix.elements[14]+=local.z;
 }
 mesh.matrixWorldNeedsUpdate=true;
 }
}
