const banner = document.querySelector("#banner")
const replay = document.querySelector("#replay")
const delay = document.querySelector("#delay")
let timer

function replayDelay() {
    clearTimeout(timer)
    banner.hidden = true
    const start = replay.getBoundingClientRect().top
    delay.value = "Waiting 1.2 seconds…"
    timer = setTimeout(() => {
        banner.hidden = false
        const distance = Math.round(replay.getBoundingClientRect().top - start)
        delay.value = "Moved " + distance + " px"
        document.body.dataset.shift = distance
    }, 1200)
}

window.addEventListener("load", replayDelay)
replay.addEventListener("click", replayDelay)
const stage = document.querySelector(".stage")
const target = document.querySelector("#target")
target.addEventListener("pointerenter", () => stage.classList.add("moved"))
stage.addEventListener("pointerleave", () => stage.classList.remove("moved"))
stage.addEventListener("click", event => {
    if (event.target instanceof HTMLButtonElement) {
        document.querySelector("#result").value = "Clicked “" + event.target.textContent + "”"
    }
})
