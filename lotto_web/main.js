import init, { generate_lotto_combo, get_last_combo } from './lotto_wasm/pkg/lotto_wasm.js';

const translations = {
    de: {
        title: "Lottozahlengenerator",
        description: "Generiert eine neue Lotto-Kombination (6 aus 49) ohne Duplikate und unerwünschte Muster.",
        generateButton: "Neue Kombination generieren",
        historyTitle: "Geschichte der Kombinationen:",
        newCombination: "Neue Kombination:"
    },
    en: {
        title: "Lottery Number Generator",
        description: "Generates a new lottery combination (6 out of 49) without duplicates and unwanted patterns.",
        generateButton: "Generate New Combination",
        historyTitle: "Combination History:",
        newCombination: "New Combination:"
    }
};

async function run() {
    await init();

    const generateBtn = document.getElementById('generate');
    const dices = document.querySelectorAll('.dice .number');
    const finalResultDiv = document.getElementById('finalResult');
    const comboList = document.getElementById('comboList');
    const langSelect = document.getElementById('langSelect');

    let currentLang = 'de'; // Default language

    // Lade gespeicherte Kombinationen aus localStorage
    let storedJson = localStorage.getItem('lotto_combinations') || '';

    // Zeige vorhandene Kombinationen
    updateHistory(storedJson);

    // Sprache setzen
    setLanguage(currentLang);

    langSelect.addEventListener('change', (e) => {
        currentLang = e.target.value;
        setLanguage(currentLang);
    });

    generateBtn.addEventListener('click', async () => {
        generateBtn.disabled = true;

        // Generiere neue Kombination im Hintergrund
        const newJson = generate_lotto_combo(storedJson);
        storedJson = newJson;
        localStorage.setItem('lotto_combinations', newJson);
        const lastCombo = get_last_combo(newJson);

        // Starte Animation
        await animateDices(lastCombo);

        // Zeige finales Ergebnis
        finalResultDiv.textContent = `${translations[currentLang].newCombination} ${lastCombo.join(', ')}`;
        finalResultDiv.style.display = 'block';

        // Aktualisiere Geschichte
        updateHistory(newJson);

        generateBtn.disabled = false;
    });

    function animateDices(finalCombo) {
        return new Promise((resolve) => {
            const diceElements = document.querySelectorAll('.dice');
            const numberElements = document.querySelectorAll('.number');

            // Setze rolling Klasse
            diceElements.forEach(dice => dice.classList.add('rolling'));

            // Animation für jede Zahl
            const animations = Array.from(numberElements).map((numberEl, index) => {
                return new Promise((res) => {
                    let count = 0;
                    const maxRolls = 20 + index * 5; // Verschiedene Dauer für jeden Würfel
                    const interval = setInterval(() => {
                        numberEl.textContent = Math.floor(Math.random() * 49) + 1;
                        count++;
                        if (count >= maxRolls) {
                            clearInterval(interval);
                            numberEl.textContent = finalCombo[index];
                            res();
                        }
                    }, 100);
                });
            });

            // Warte auf alle Animationen
            Promise.all(animations).then(() => {
                diceElements.forEach(dice => dice.classList.remove('rolling'));
                resolve();
            });
        });
    }

    function setLanguage(lang) {
        document.getElementById('title').textContent = translations[lang].title;
        document.getElementById('description').textContent = translations[lang].description;
        generateBtn.textContent = translations[lang].generateButton;
        document.querySelector('#history h2').textContent = translations[lang].historyTitle;
    }

    function updateHistory(json) {
        const data = JSON.parse(json || '{"combinations":[]}');
        comboList.innerHTML = '';
        data.combinations.forEach(combo => {
            const li = document.createElement('li');
            li.textContent = combo.join(', ');
            comboList.appendChild(li);
        });
    }
}

run();