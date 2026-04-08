const canvas = document.getElementById('game');
const ctx = canvas.getContext('2d');
const scoreEl = document.getElementById('score');
const speedEl = document.getElementById('speed');
const startBtn = document.getElementById('startBtn');
const pauseBtn = document.getElementById('pauseBtn');
const restartBtn = document.getElementById('restartBtn');

const TILE = 20;
const COLS = canvas.width / TILE;
const ROWS = canvas.height / TILE;

let snake, dir, food, score, speed, running, timer;

function reset(){
  snake = [{x: Math.floor(COLS/2), y: Math.floor(ROWS/2)}];
  dir = {x:1,y:0};
  placeFood();
  score = 0;
  speed = 6;
  running = false;
  updateHUD();
  draw();
}

function placeFood(){
  while(true){
    const x = Math.floor(Math.random()*COLS);
    const y = Math.floor(Math.random()*ROWS);
    if(!snake.some(s=>s.x===x && s.y===y)){
      food = {x,y};
      return;
    }
  }
}

function updateHUD(){
  scoreEl.textContent = score;
  speedEl.textContent = speed;
}

function draw(){
  ctx.clearRect(0,0,canvas.width,canvas.height);
  // grid
  ctx.strokeStyle = 'rgba(255,255,255,0.02)';
  for(let x=0;x<=canvas.width;x+=TILE) ctx.beginPath(),ctx.moveTo(x,0),ctx.lineTo(x,canvas.height),ctx.stroke();
  for(let y=0;y<=canvas.height;y+=TILE) ctx.beginPath(),ctx.moveTo(0,y),ctx.lineTo(canvas.width,y),ctx.stroke();

  // food
  ctx.fillStyle = '#ff6b6b';
  roundRect(food.x*TILE+2, food.y*TILE+2, TILE-4, TILE-4, 6, true, false);

  // snake
  for(let i=0;i<snake.length;i++){
    const s = snake[i];
    ctx.fillStyle = i===0 ? '#7ee787' : '#4bd26b';
    roundRect(s.x*TILE+1, s.y*TILE+1, TILE-2, TILE-2, 4, true, false);
  }
}

function roundRect(x, y, w, h, r, fill, stroke) {
  if (typeof r === 'undefined') r = 5;
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
  if (fill) ctx.fill();
  if (stroke) ctx.stroke();
}

function step(){
  const head = {x: snake[0].x + dir.x, y: snake[0].y + dir.y};
  // wall wrap
  head.x = (head.x + COLS) % COLS;
  head.y = (head.y + ROWS) % ROWS;

  // self collision
  if(snake.some((s,idx)=>idx>0 && s.x===head.x && s.y===head.y)){
    gameOver();
    return;
  }

  snake.unshift(head);

  if(head.x===food.x && head.y===food.y){
    score += 10;
    speed = Math.min(20, speed + 0.25);
    placeFood();
  }else{
    snake.pop();
  }

  updateHUD();
  draw();
}

function gameOver(){
  running = false;
  clearInterval(timer);
  alert('游戏结束，得分: ' + score);
}

function start(){
  if(running) return;
  running = true;
  timer = setInterval(step, 1000/ speed);
}

function pause(){
  if(!running) return;
  running = false;
  clearInterval(timer);
}

function restart(){
  clearInterval(timer);
  reset();
  start();
}

startBtn.addEventListener('click', start);
pauseBtn.addEventListener('click', ()=>{
  if(running) pause(); else start();
});
restartBtn.addEventListener('click', restart);

window.addEventListener('keydown', e=>{
  const key = e.key;
  if(key === ' '){ e.preventDefault(); if(running) pause(); else start(); return; }
  const mapping = {
    ArrowUp: {x:0,y:-1}, ArrowDown:{x:0,y:1}, ArrowLeft:{x:-1,y:0}, ArrowRight:{x:1,y:0},
    w:{x:0,y:-1}, s:{x:0,y:1}, a:{x:-1,y:0}, d:{x:1,y:0}
  };
  const nd = mapping[key];
  if(nd){
    // prevent reverse
    if(snake.length>1 && snake[0].x + nd.x === snake[1].x && snake[0].y + nd.y === snake[1].y) return;
    dir = nd;
  }
});

// initialize
reset();
