/**
 * Rules reference data — Nepal Academy orthography standard sections.
 *
 * Each section maps to a category_code used in diagnostics.
 * `tooltip` is the one-line hover summary; `summary` is the full explanation.
 */
import { escapeHtml } from './utils.js';

export const RULES_SECTIONS = [
  {
    title: 'ह्रस्व/दीर्घ स्वर नियम',
    categoryCode: 'HrasvaDirgha',
    tooltip: 'उत्पत्तिअनुसार इ/ई, उ/ऊ को ह्रस्व/दीर्घ प्रयोग',
    summary:
      'तत्सम शब्दमा मूल दीर्घ/ह्रस्व संरचना कायम राखिन्छ। तद्भव, झर्रा र आगन्तुक शब्दमा नेपाली प्रयोगअनुसार ह्रस्व/दीर्घ लेखिन्छ। उपसर्गजन्य, द्वि/त्रि-पूर्व, र धेरै आगन्तुक शब्दमा ह्रस्व लेखन प्रचलित हुन्छ।',
    examples: [
      { wrong: 'मीठो', correct: 'मिठो' },
      { wrong: 'पीरो', correct: 'पिरो' },
      { wrong: 'भनि', correct: 'भनी' },
      { wrong: 'पहाडि', correct: 'पहाडी' },
    ],
    subRules: [
      'तत्सम शब्दमा मूल दीर्घ कायम',
      'सुरु, बीच र अन्त्यको स्वरका छुट्टाछुट्टै नियम',
      'शब्दको उत्पत्तिसँगै शब्दवर्ग र प्रत्यय पनि हेर्नुपर्छ',
      'स्त्रीलिङ्गी नाम र विध्यर्थक क्रियाको अन्त्यमा दीर्घ',
    ],
    referenceTargets: [
      {
        id: 'ka-a',
        label: '(अ) शब्दका सुरुमा ह्रस्व/दीर्घ',
        status: 'implemented',
        summary: 'उपसर्ग, अव्युत्पन्न/आगन्तुक नाम, विशेषण, सङ्ख्या, धातु र क्रियापद, अव्यय, र अनुकरणात्मक शब्दका मुख्य नियमहरू कार्यान्वयनमा छन्।',
        examples: ['सूमार्ग -> सुमार्ग', 'ऊन्नाइस -> उन्नाइस', 'भीत्र -> भित्र'],
      },
      {
        id: 'ka-aa',
        label: '(आ) शब्दका बीचमा ह्रस्व/दीर्घ',
        status: 'partial',
        summary: '-इक/-इका/-इत प्रत्यय परिवार, बीचको स्वर-दीर्घ सम्बन्धी नाम, विशेषण, क्रियारूप (खाऊन् -> खाउन्), अव्यय, र आगन्तुक वर्ग प्रणालीगत रूपमा समेटिएका छन्।',
        examples: ['अभीमान -> अभिमान', 'पत्रीका -> पत्रिका', 'कुकूर -> कुकुर', 'खाऊन् -> खाउन्'],
      },
      {
        id: 'ka-i',
        label: '(इ) शब्दका अन्त्यमा ह्रस्व',
        status: 'partial',
        summary: 'स्थानवाचक, अव्यय, केही प्रत्यय, र निश्चित अन्त्यरूपका नियमहरू लागू छन्; सबै क्रियारूपहरू सुरक्षित रूपमा समेटिएका छैनन्।',
        examples: ['आलू -> आलु', 'निम्ती -> निम्ति', 'त्यती -> त्यति'],
      },
      {
        id: 'ka-ii',
        label: '(ई) शब्दका सुरुमा दीर्घ',
        status: 'partial',
        summary: 'सु-उपसर्ग लागेका उकारादि शब्दका केही सुरक्षित ढाँचाहरू लागू छन्; संस्कृतजन्य सबै दीर्घ-आदि शब्दहरू अझै समेटिएका छैनन्।',
        examples: ['सुक्ति -> सूक्ति', 'सुक्त -> सूक्त'],
      },
      {
        id: 'ka-u',
        label: '(उ) शब्दका बीचमा दीर्घ',
        status: 'implemented',
        summary: 'प्रत्यय-आधारित बीचको दीर्घ स्वर ढाँचाहरूका मुख्य वर्गहरू लागू छन्।',
        examples: ['एकिकरण -> एकीकरण', 'एकिकृत -> एकीकृत'],
      },
      {
        id: 'ka-uu',
        label: '(ऊ) शब्दका अन्त्यमा दीर्घ',
        status: 'partial',
        summary: 'स्त्रीलिङ्गी नाम (भाउजू, फुपू), विध्यर्थक तथा स्त्रीलिङ्गी क्रिया (जाऊ, गई), सर्वनाम, जाति/थर, स्थान/भाषा र सङ्ख्यावाचक शब्दका निर्दिष्ट वर्गमा अन्त्यको इ/उ दीर्घ हुन्छ। ई, वती र वी जस्ता प्रत्यय लागेका शब्दमा पनि दीर्घ लेखिन्छ। नियम ४ र ६ का सूचीकृत स्त्रीलिङ्गी विशेषण र निर्जीव नाममा ईकार दीर्घ हुन्छ। शैक्षणिक व्याकरण (थ) ले निर्जीव नामसँगै सम्धी, जोगी, खसी र हात्ती जस्ता सूचीकृत सजीव नाममा पनि दीर्घ ई लेख्न भन्छ। विभक्ति जोडिँदा मूल शब्दको दीर्घ कायम रहन्छ (हात्तीको, खसीलाई); नयाँ शब्दको लिङ्ग वा सजीवता अन्त्यको स्वरबाट मात्र ठहर गरिँदैन।',
        examples: ['योगि -> योगी', 'दुइ -> दुई', 'भाउजु -> भाउजू', 'चुच्चि -> चुच्ची', 'फर्सि -> फर्सी', 'कागति -> कागती', 'हात्ति -> हात्ती', 'हात्तिको -> हात्तीको'],
      },
      {
        id: 'saishanik-final-i-verbs',
        label: 'शैक्षणिक व्याकरण (ब)/(भ): क्रियाको अन्त्यमा दीर्घ ई',
        status: 'partial',
        summary: 'शैक्षणिक व्याकरण (ब) अनुसार स्त्रीलिङ्गी समापक क्रियाको अन्त्यमा ईकार दीर्घ हुन्छ (गौरीले खाजा बनाई)। (भ) अनुसार एरको सट्टा प्रयोग हुने कृदन्तको अन्त्यमा पनि ईकार दीर्घ हुन्छ (पढी = पढेर)। दिइ → दिई र नभइ → नभई जस्ता सुधार यसै आधारमा सुझाइन्छन्। तर मिलाइ जस्ता भाववाचक नाम, पारि जस्ता अव्यय र ‘लेखि’को छुट्टै अव्यय अर्थमा ह्रस्व रूप पनि सही हुन्छ। यस्तो द्विअर्थी प्रयोग छुट्याउन वाक्यको सन्दर्भ चाहिन्छ; सबै छोटा इकारान्त शब्दलाई दीर्घ बनाइँदैन। पूरा पारि घर फर्कियो जस्ता सीमित क्रिया-निर्माणमा पारी सुझाइन्छ, तर खोला पारि बस्छ मा ह्रस्व नै रहन्छ। चिठी लेखि पठायो जस्ता सूचीकृत सन्दर्भमा लेखी भन्ने सम्भावना समीक्षा गर्न सुझाइन्छ; यो निश्चित त्रुटि होइन र सबै सच्याउने कार्यले यसलाई बदल्दैन। पठाइन्, पठाइयो र पठाउँछ जस्ता एउटै धातुका सूचीकृत रूप र पत्रहरूलाई जस्ता विभक्तियुक्त कर्म पनि यस जाँचमा समेटिन्छन् (पत्रहरूलाई लेखि पठाइन्)। पत्रको वा तिम्रा जस्ता सम्बन्धबोधक रूपबाट कर्म ठहर गरिँदैन। उद्धरण, विरामचिह्न वा नयाँ हरफ पार गरेर सन्दर्भ जोडिँदैन; सूचीबाहिरका प्रयोगमा स्वतः निर्णय गरिँदैन।',
        examples: ['दिइ -> दिई', 'नभइ -> नभई', 'पढी = पढेर', 'गौरीले खाजा बनाई ।'],
      },
      {
        id: 'saishanik-abbreviations',
        label: 'शैक्षणिक व्याकरण (छ): सङ्क्षिप्त रूप',
        status: 'implemented',
        summary: 'शैक्षणिक व्याकरण (छ) अनुसार थोप्लासहितका अङ्ग्रेजी/संक्षिप्त रूप (बी.बी.सी., सी.डी.ओ.) मा दीर्घ र जोडिएका रूप (बिबिसी, सिडिओ, युनेस्को, युनिसेफ, पिएचडी) मा ह्रस्व स्वर लेखिन्छ। त्रि.वि., वि.सं., प्रा.लि. जस्ता नेपाली सङ्क्षिप्त रूप यथावत् रहन्छन्।',
        examples: ['बीबीसी -> बिबिसी', 'बि.बि.सि. -> बी.बी.सी.', 'यूनेस्को -> युनेस्को', 'सी.डी.ओ.'],
      },
    ],
  },
  {
    title: 'चन्द्रबिन्दु/शिरबिन्दु नियम',
    categoryCode: 'Chandrabindu',
    tooltip: 'तत्सममा शिरबिन्दु/पञ्चम, तद्भव-देशजमा चन्द्रबिन्दु',
    summary:
      'प्रज्ञा नियम ३(ख)(अ)-१ अनुसार तत्सम शब्दमा य, र, ल, व, श, ष, स, ह र ज्ञ अघि शिरबिन्दु (ं) हुन्छ। ३(ख)(अ)-२ अनुसार कदेखि मसम्मका स्पर्श व्यञ्जनअघि सोही वर्गको पञ्चम वर्ण हुन्छ (संकेत → सङ्केत)। तद्भव र आगन्तुक शब्दमा ३(ख)(अ)-३ अनुसार उच्चारणअनुसार नासिक्य व्यञ्जन र ३(ख)(आ)-१ अनुसार नासिक्य स्वरमा चन्द्रबिन्दु (ँ) लेखिन्छ।',
    examples: [
      { wrong: 'सिँह', correct: 'सिंह' },
      { wrong: 'आउछ', correct: 'आउँछ' },
      { wrong: 'जान्छौ', correct: 'जान्छौँ' },
      { wrong: 'बांस', correct: 'बाँस' },
    ],
    subRules: [
      'तत्सममा पञ्चम वर्ण + अनुस्वार',
      'तद्भवमा चन्द्रबिन्दु',
      'वर्गीय नासिक्यमा पञ्चम वर्ण',
    ],
    referenceTargets: [
      {
        id: 'kha-a',
        label: '(अ) पञ्चम वर्ण प्रयोग',
        status: 'implemented',
        summary: 'प्रज्ञा नियम ३(ख)(अ)-२ अनुसार तत्सम शब्दमा क, ख, ग र घ अघि ङ्, च, छ, ज र झ अघि ञ्, ट, ठ, ड र ढ अघि ण्, त, थ, द र ध अघि न्, अनि प, फ, ब र भ अघि म् लेखिन्छ। स्रोतले संकेतलाई अशुद्ध र सङ्केतलाई शुद्ध मानेको छ; शुद्ध/अशुद्ध तालिकामा संघीय → सङ्घीय पनि छ। तर ३(ख)(अ)-३ अनुसार तद्भव र आगन्तुक शब्दमा तत्समको यो नियम लगाइँदैन: झन्डा र इन्जिन जस्ता रूप उच्चारणअनुसार लेखिन्छन्। कांग्रेस आगन्तुक राजनीतिक नाम हो; काङ्ग्रेसको सुझाव शब्दकोशमा आधारित छ, तत्सम उदाहरणमा होइन। प्रचलित लेखन रोज्दा संघीय, कांग्रेस र संकेत जस्ता समीक्षा गरिएका रूप वैकल्पिक रूपमा देखाइन्छन्; कडा जाँचमा त्रुटि मानिन्छन्। सुझाव शब्दको उत्पत्ति र शब्दकोशमा समर्थित रूपका आधारमा दिइन्छ।',
        examples: ['संकेत -> सङ्केत', 'संघीय -> सङ्घीय', 'झण्डा -> झन्डा', 'इञ्जिन -> इन्जिन'],
      },
      {
        id: 'kha-aa',
        label: '(आ) चन्द्रबिन्दु/शिरबिन्दु',
        status: 'implemented',
        summary: 'चन्द्रबिन्दु र शिरबिन्दुसम्बन्धी मुख्य तद्भव/तत्सम प्रयोगका ढाँचाहरू लागू छन्।',
        examples: ['आउछ -> आउँछ', 'बांस -> बाँस'],
      },
    ],
  },
  {
    title: 'श/ष/स प्रयोग नियम',
    categoryCode: 'ShaShaS',
    tooltip: 'श/ष/स को प्रयोग शब्दको उत्पत्तिअनुसार',
    summary:
      'श, ष, स उस्तै उच्चारणजस्ता देखिए पनि उत्पत्तिअनुसार फरक लेखिन्छन्। तत्सममा मूल रूप कायम राखिन्छ (जस्तै श/ष), तद्भव र अन्यमा प्रचलित नेपाली रूप मान्य हुन्छ।',
    examples: [
      { wrong: 'सान्ति', correct: 'शान्ति' },
      { wrong: 'सेष', correct: 'शेष' },
      { wrong: 'एशिया', correct: 'एसिया' },
    ],
    subRules: [
      'तत्सममा ष कायम',
      'तद्भवमा स/श प्रयोग',
      'ऋ तत्सम शब्दमा मात्र',
    ],
  },
  {
    title: 'ब/व प्रयोग नियम',
    categoryCode: 'BaVa',
    tooltip: 'तत्सम र प्रचलित वर्गअनुसार ब र व को सही प्रयोग',
    summary:
      'उस्तै उच्चारणका कारण ब र व धेरै शब्दमा गडबड हुन्छन्। तत्सम शब्दमा मूल व कायम राखिन्छ (विद्या, विज्ञान, विदेश), र केही नेपाली/प्रचलित वर्गमा ब रूप मान्य हुन्छ।',
    examples: [
      { wrong: 'बिद्या', correct: 'विद्या' },
      { wrong: 'बिकास', correct: 'विकास' },
      { wrong: 'बिज्ञान', correct: 'विज्ञान' },
    ],
    subRules: [
      'तत्सममा व कायम',
      'प्रचलित नेपाली वर्गमा आवश्यक ठाउँमा ब',
      'ओ-श्रेणीका शब्द/क्रियारूप अलग्गै चिन्ने',
    ],
  },
  {
    title: 'ऋ/कृ प्रयोग नियम',
    categoryCode: 'RiKri',
    tooltip: 'ऋ तत्सममा; तद्भव/आगन्तुकमा रि/कृ वा प्रचलित रूप',
    summary:
      'ऋ/ृ संरचना तत्सम शब्दमा जस्ताको तस्तै राखिन्छ (ऋषि, ऋण, कृति)। तद्भव, देशज र आगन्तुक शब्दमा प्रायः रि/कृ वा चल्तीको नेपाली रूप प्रयोग हुन्छ।',
    examples: [
      { wrong: 'रिषि', correct: 'ऋषि' },
      { wrong: 'रितु', correct: 'ऋतु' },
      { wrong: 'क्रिति', correct: 'कृति' },
    ],
    subRules: [
      'तत्सममा ऋ कायम',
      'तद्भवमा रि/कृ',
    ],
  },
  {
    title: 'हलन्त नियम',
    categoryCode: 'Halanta',
    tooltip: 'हलन्त र अजन्त प्रयोग शब्दरूप/क्रियारूपअनुसार',
    summary:
      'हलन्त (खुट्टा काट्ने) र अजन्त (नकाट्ने) प्रयोगले अर्थ र मानक रूप दुवैमा प्रभाव पार्छ। धातु, केही क्रियारूप र मान्/वान्/वत् प्रत्यययुक्त शब्दमा हलन्त लाग्छ; धेरै सर्वनाम, अव्यय, सामान्य समापक क्रियारूप, र हलन्त उच्चारण हुने आगन्तुक शब्दहरू अजन्त लेखिन्छन्।',
    examples: [
      { wrong: 'महान', correct: 'महान्' },
      { wrong: 'जगत', correct: 'जगत्' },
      { wrong: 'कोट्', correct: 'कोट' },
    ],
    subRules: [
      'शब्दान्तमा हलन्त',
      'संयुक्ताक्षर बन्ने ठाउँमा हलन्त नलगाउने',
    ],
    referenceTargets: [
      {
        id: 'nga-halanta',
        label: 'हलन्त प्रयोग',
        status: 'implemented',
        summary: 'हलन्त चाहिने मुख्य शब्दरूप र प्रत्यय-आधारित ढाँचाहरू कार्यान्वयनमा छन्। केही प्रयोगहरू सन्दर्भअनुसार अस्पष्ट हुन सक्छन्।',
        examples: ['महान -> महान्', 'जगत -> जगत्'],
      },
      {
        id: 'nga-vibhakti-zwnj',
        label: 'हलन्त शब्दमा विभक्ति (ZWNJ)',
        status: 'implemented',
        summary: 'हलन्त शब्दमा विभक्ति वा हरू जोड्दा अन्तिम वर्णको रूप जोगाउन बीचमा ZWNJ (U+200C) राख्ने सुझाव। प्रज्ञाका स्रोतमा ZWNJ को छुट्टै नियम नभेटिएकाले यो त्रुटि होइन, वैकल्पिक सुझाव हो।',
        examples: ['संसद्मा -> संसद्‌मा', 'श्रीमान्को -> श्रीमान्‌को'],
      },
      {
        id: 'ra-ya-zwj',
        label: 'र्‍य र र्य (ZWJ)',
        status: 'implemented',
        summary: 'शब्दकोश वा क्रियारूपको प्रमाण भएका नेपाली मूलका शब्दमा ZWJ (U+200D) राखेर र्‍य, र संस्कृत तत्सम शब्दमा रेफसहित र्य लेख्ने सुझाव। प्रज्ञाका स्रोतमा यसको छुट्टै नियम नभेटिएकाले यो त्रुटि होइन, वैकल्पिक सुझाव हो।',
        examples: ['भर्याङ -> भर्‍याङ', 'गर्यो -> गर्‍यो', 'सूर्‍य -> सूर्य'],
      },
      {
        id: 'nga-ajanta',
        label: 'अजन्त प्रयोग',
        status: 'implemented',
        summary: 'अजन्त रूपका मुख्य ढाँचाहरू छुट्टै नियमबाट सम्हालिएका छन्, ताकि हलन्त र अजन्त नियम मिश्रित नहोस्। PS शैक्षणिक व्याकरणका आगन्तुक उदाहरणहरू पनि अजन्त inventory बाट समेटिएका छन्।',
        examples: ['राम् -> राम', 'कोट् -> कोट', 'टेलिफोन् -> टेलिफोन'],
      },
    ],
  },
  {
    title: 'क्ष/छ/छ्य र ज्ञ/ग्याँ/ग्या भेद नियम',
    categoryCode: 'KshaChhya',
    tooltip: 'तत्सममा क्ष/ज्ञ, अन्यमा छ/छे/छ्य वा ग्याँ/ग्या',
    summary:
      'तत्सम शब्दमा क्ष र ज्ञ संयुक्त व्यञ्जन कायम राखिन्छ (क्षेत्र, ज्ञान, विज्ञान)। तद्भव/देशज/आगन्तुक शब्दमा छ/छे/छ्य वा ग्याँ/ग्या प्रचलित हुन सक्छ (जस्तै ग्याँस, ग्यारेज)।',
    examples: [
      { wrong: 'छत्रिय', correct: 'क्षत्रिय' },
      { wrong: 'छमा', correct: 'क्षमा' },
      { wrong: 'छेत्र', correct: 'क्षेत्र' },
      { wrong: 'अग्यान', correct: 'अज्ञान' },
      { wrong: 'प्रग्या', correct: 'प्रज्ञा' },
    ],
    subRules: [
      'तत्सममा क्ष/ज्ञ कायम',
      'तद्भव/आगन्तुकमा छे/छ्य वा ग्याँ/ग्या हुन सक्छ',
    ],
  },
  {
    title: 'आदिवृद्धि नियम',
    categoryCode: 'AadhiVriddhi',
    tooltip: 'उपसर्ग वा मूलरूपका कारण शब्दको आदिमा वृद्धि-रूप कायम वा सुधार',
    summary:
      'आदिवृद्धि सम्बन्धी शब्दहरूमा प्रचलित नेपाली मानक र Academy सिफारिसअनुसार सुरुवाती स्वररूप मिलाइन्छ। यो सामान्य ह्रस्व/दीर्घ नियमबाट अलग पहिचानयोग्य उपवर्ग हो।',
    examples: [
      { wrong: 'अत्याधिक', correct: 'अत्यधिक' },
    ],
    subRules: [
      'वृद्धि-रूपको मानक लेखाइ',
    ],
  },
  {
    title: 'य/ए भेद नियम',
    categoryCode: 'YaE',
    tooltip: 'शब्दादिमा य र ए को सही प्रयोग',
    summary:
      'तत्सम शब्दमा य (यज्ञ, यथार्थ) र एक-मूलका शब्दमा ए (एक, एकता) प्रयोग हुन्छ। शब्दको सुरुमा य र ए को भेद राख्ने।',
    examples: [
      { wrong: 'एथार्थ', correct: 'यथार्थ' },
      { wrong: 'यकता', correct: 'एकता' },
    ],
    subRules: [
      'तत्सममा य प्रयोग (यज्ञ, यथार्थ)',
      'एक-मूलका शब्दमा ए प्रयोग (एक, एकता)',
    ],
  },
  {
    title: 'ज्ञ/ग्याँ/ग्या भेद नियम',
    categoryCode: 'GyaGyan',
    tooltip: 'तत्सममा ज्ञ, आगन्तुक/चल्तीमा ग्याँ/ग्या',
    summary:
      'तत्सम शब्दमा ज्ञ संयुक्त व्यञ्जन कायम राखिन्छ (ज्ञान, प्रज्ञा, अज्ञान)। केही आगन्तुक वा प्रचलित नेपाली शब्दमा ग्याँ/ग्या रूप लेखिन सक्छ (जस्तै ग्याँस, ग्यारेज)।',
    examples: [
      { wrong: 'अग्यान', correct: 'अज्ञान' },
      { wrong: 'प्रग्या', correct: 'प्रज्ञा' },
    ],
    subRules: [
      'तत्सममा ज्ञ कायम',
      'आगन्तुक/चल्तीमा ग्याँ/ग्या हुन सक्छ',
    ],
  },
  {
    title: 'सन्धि नियम',
    categoryCode: 'Sandhi',
    tooltip: 'स्वर/विसर्ग/व्यञ्जन सन्धि नियम',
    summary:
      'नेपाली वर्णविन्यासमा सन्धि — स्वर सन्धि, विसर्ग सन्धि, र व्यञ्जन सन्धि — संस्कृत व्याकरणको नियमअनुसार गर्ने। तत्सम शब्दमा सन्धि कायम, तद्भवमा प्रचलनअनुसार।',
    examples: [
      { wrong: 'अत्याधिक', correct: 'अत्यधिक' },
      { wrong: 'कवि + इन्द्र', correct: 'कवीन्द्र' },
      { wrong: 'देव + ऋषि', correct: 'देवर्षि' },
      { wrong: 'वाक् + दान', correct: 'वाग्दान' },
      { wrong: 'नि + शुल्क', correct: 'निःशुल्क' },
    ],
    subRules: [
      'स्वर सन्धि (दीर्घ, गुण, वृद्धि, यण्, अयादि)',
      'विसर्ग सन्धि',
      'व्यञ्जन सन्धि (स्वरीकरण, अनुनासिकीकरण, समीकरण)',
    ],
  },
  {
    title: 'शुद्ध-अशुद्ध शब्द तालिका',
    categoryCode: 'ShuddhaTable',
    tooltip: 'शब्द तालिका, पदयोग/पदवियोग, र प्रयोगगत सुधार',
    summary:
      'प्रज्ञा-प्रतिष्ठानको शुद्ध/अशुद्ध सूची, पदयोग/पदवियोग नियम, र पद-प्रयोगगत सुधार यस खण्डमा पर्छन्। शब्दकोशीय रूप, जोडेर/छुट्याएर लेखाइ, र प्रचलित अशुद्ध रूपहरूको मानकीकरण यही आधारमा गरिन्छ। समीक्षा गरिएका आधुनिक प्रचलित रूपहरू कडा मोडबाहिर सुझावका रूपमा मात्र देखिन सक्छन्।',
    examples: [
      { wrong: 'प्रसाशन', correct: 'प्रशासन' },
      { wrong: 'संघीय', correct: 'सङ्घीय' },
      { wrong: 'आज्ञा अनुसार', correct: 'आज्ञाअनुसार' },
      { wrong: 'तिमी भन्दा', correct: 'तिमीभन्दा' },
      { wrong: 'उपरोक्त', correct: 'उपर्युक्त' },
    ],
    subRules: [
      'शुद्ध-अशुद्ध पदसूचीअनुसार मानक रूप चयन',
      'उपसर्ग, प्रत्यय, विभक्ति, नामयोगीमा पदयोग',
      'निपात, केही क्रियारूप र पूर्ण द्वित्वमा पदवियोग',
      'शैक्षणिक व्याकरणअनुसार तिर्यक् रूपको प्रयोग',
      'कहिलेकाहीँ अर्थभेदका कारण शैलीगत सुझाव मात्र हुन सक्छ',
    ],
    referenceTargets: [
      {
        id: 'table-core',
        label: 'शब्द तालिका र मानक रूप',
        status: 'implemented',
        summary: 'शुद्ध/अशुद्ध तालिकाका कोर मानक रूपहरू सीधै सन्दर्भको रूपमा प्रयोग हुन्छन्।',
        examples: ['प्रसाशन -> प्रशासन', 'उपरोक्त -> उपर्युक्त'],
      },
      {
        id: 'padayog',
        label: 'पदयोग',
        status: 'partial',
        summary: 'शब्दकोशको आधार भएका नामसँग सरह (सूचना ३(घ)-११) र विभक्तिरहित आधारसँग सम्म (शैक्षणिक व्याकरण ५(अ)(ख)) जोडिन्छन्। घरको सम्म र मानिसको सरह जस्ता विभक्तियुक्त रूपमा यो जोडाइ गरिँदैन। जस्तो/जस्तै/जत्रो/जसरी छुट्टै लेख्ने शैक्षणिक नियम कायम छ। अन्य पदयोग नियमको कार्यान्वयन आंशिक छ।',
        examples: ['आज्ञा अनुसार -> आज्ञाअनुसार', 'घर सम्म -> घरसम्म', 'मानिस सरह -> मानिससरह'],
      },
      {
        id: 'padabiyog',
        label: 'पदवियोग',
        status: 'partial',
        summary: 'छुट्याएर लेखिने केही मुख्य phrase नियमहरू पाठ-स्तर जाँचमा लागू छन्।',
        examples: ['सबै पदवियोग नियमहरू अझै पूर्ण कार्यान्वयनमा पुगेका छैनन्'],
      },
      {
        id: 'tiryak-ka',
        label: 'तिर्यक् ७(क)',
        status: 'implemented',
        summary: "'एको' वा 'नु' अन्त्यका कृदन्त शब्दका पछाडि 'ले' वा 'मा' विभक्ति लाग्दा तिर्यक् रूप लेखिन्छ।",
        examples: ['भएकोमा -> भएकामा', 'गर्नुले -> गर्नाले'],
      },
      {
        id: 'tiryak-kha',
        label: 'तिर्यक् ७(ख)',
        status: 'implemented',
        summary: 'विभक्तियुक्त सर्वनाम तिर्यक् रूपमा लेखिन्छ।',
        examples: ['योले -> यसले', 'यो ले -> यसले'],
      },
      {
        id: 'tiryak-ga',
        label: 'तिर्यक् ७(ग)',
        status: 'implemented',
        summary: 'विभक्तियुक्त विशेष्यअघि आउने सर्वनाम वा निर्देशक पनि तिर्यक् रूपमा लेखिन्छ।',
        examples: ['यो प्रसारणका -> यस प्रसारणका'],
      },
      {
        id: 'saishanik-padayog-nga-swarup',
        label: 'शैक्षणिक पदयोग (ङ)',
        status: 'implemented',
        summary: "'रूपमा/रूपले' भन्ने अभिप्रायमा आउने 'स्वरूप' अघिल्लो नामिक अंशसँग जोडेर लेखिन्छ।",
        examples: ['फल स्वरूप -> फलस्वरूप', 'परिणाम स्वरूप -> परिणामस्वरूप'],
      },
      {
        id: 'saishanik-padayog-gha-bound',
        label: 'शैक्षणिक पदयोग (घ)',
        status: 'implemented',
        summary: 'आधार तत्त्वसँग समास हुँदा बद्ध प्रकृतिका वा प्रत्ययवत् शब्दको अंश (बद्ध, पूर्वक, मूलक, शील आदि) जोडेर लेखिन्छ।',
        examples: ['एकता बद्ध -> एकताबद्ध', 'सम्मान पूर्वक -> सम्मानपूर्वक'],
      },
      {
        id: 'saishanik-padayog-nya-middle-name',
        label: 'शैक्षणिक पदयोग (ञ)',
        status: 'implemented',
        summary: 'नाम र थरका बिचमा आउने मध्यवर्ती नामलाई एकै डिकामा जोडेर लेखिन्छ।',
        examples: ['लक्ष्मी प्रसाद देवकोटा -> लक्ष्मीप्रसाद देवकोटा'],
      },
      {
        id: 'saishanik-padayog-ta-ekarthi',
        label: 'शैक्षणिक पदयोग (ट)',
        status: 'implemented',
        summary: 'एकार्थी स्थान नाम वा दुई शब्दबाट बनेका एकार्थी शब्द पदयोग गरेर लेखिन्छन्।',
        examples: ['प्रधान मन्त्री -> प्रधानमन्त्री', 'शुभ कामना -> शुभकामना'],
      },
      {
        id: 'saishanik-padabiyog-ka-vibhakti-namayogi',
        label: 'शैक्षणिक पदवियोग (क)',
        status: 'implemented',
        summary: 'विभक्तिपछि आउने नामयोगी अलग डिकामा लेखिन्छन्।',
        examples: ['दीपेशकानिम्ति -> दीपेशका निम्ति', 'उसकोभन्दा -> उसको भन्दा'],
      },
      {
        id: 'saishanik-padabiyog-kha-institution',
        label: 'शैक्षणिक पदवियोग (ख)',
        status: 'implemented',
        summary: 'शैक्षणिक व्याकरण ५(आ)(ख) को समीक्षित सूचीमा भएका संस्थागत वा विषयगत पदहरू अलग डिकामा लेखिन्छन्। सेवा वा व्यवस्था जस्ता अंश छुट्याउन सकिँदैमा शब्द अशुद्ध हुँदैन; वायुसेवा, जनसेवा र राज्यव्यवस्था स्वतः छुट्याइँदैनन्। शब्दको बनोटको जानकारी र पदवियोगको सुधार फरक हुन्।',
        examples: ['नेपालसरकार -> नेपाल सरकार', 'परराष्ट्रमन्त्रालय -> परराष्ट्र मन्त्रालय'],
      },
      {
        id: 'saishanik-padabiyog-ga-dwitva',
        label: 'शैक्षणिक पदवियोग (ग)',
        status: 'implemented',
        summary: 'सार्थक द्वित्व शब्द पदवियोग गरी लेखिन्छन्।',
        examples: ['जहाँजहाँ -> जहाँ जहाँ', 'राम्रोराम्रो -> राम्रो राम्रो'],
      },
      {
        id: 'saishanik-padabiyog-gha-namik-kriya',
        label: 'शैक्षणिक पदवियोग (घ)',
        status: 'implemented',
        summary: 'यस्तै नामिक क्रियासँग आउने नाम अलग डिकामा लेखिन्छन्।',
        examples: ['थाहापाउनु -> थाहा पाउनु', 'मनपर्नु -> मन पर्नु'],
      },
      {
        id: 'saishanik-padabiyog-nga-gari',
        label: 'शैक्षणिक पदवियोग (ङ)',
        status: 'implemented',
        summary: 'रीति जनाउने इकारान्त क्रियालाई अघिल्लो शब्दसँग पदवियोग गरी लेखिन्छ।',
        examples: ['बुझिनेगरी -> बुझिने गरी', 'ढिलोगरी -> ढिलो गरी'],
      },
      {
        id: 'saishanik-padabiyog-ca-nipat',
        label: 'शैक्षणिक पदवियोग (च)',
        status: 'implemented',
        summary: 'शब्दाश्रित र वाक्याश्रित निपातहरू पदवियोग गरी लेखिन्छन्।',
        examples: ['रामनै -> राम नै', 'आउँछखै -> आउँछ खै'],
      },
      {
        id: 'saishanik-padabiyog-cha-jana',
        label: 'शैक्षणिक पदवियोग (छ)',
        status: 'implemented',
        summary: "'जना' शब्द अलग डिकामा लेखिन्छ।",
        examples: ['आठजना -> आठ जना', 'पाँचजना -> पाँच जना'],
      },
      {
        id: 'saishanik-padabiyog-ja-divisive-na',
        label: 'शैक्षणिक पदवियोग (ज)',
        status: 'implemented',
        summary: "विभाजक 'न' पदवियोग गरेर लेखिन्छ।",
        examples: ['नराम -> न राम', 'नरामले -> न रामले'],
      },
      {
        id: 'saishanik-padabiyog-nya-title',
        label: 'शैक्षणिक पदवियोग (ञ)',
        status: 'implemented',
        summary: 'व्यक्ति, जाति, स्थान आदिको शीर्ष नाम जनाउने पद अलग डिकामा लेखिन्छ।',
        examples: ['मुगुजिल्ला -> मुगु जिल्ला', 'राराताल -> रारा ताल'],
      },
      {
        id: 'saishanik-padabiyog-ta-multiword-samasa',
        label: 'शैक्षणिक पदवियोग (ट)',
        status: 'implemented',
        summary: 'दुईभन्दा बढी शब्दबाट बनेका समस्त शब्द पदवियोग गरी लेखिन्छन्।',
        examples: ['लोकसेवाआयोग -> लोक सेवा आयोग', 'नेपालविद्युत्प्राधिकरण -> नेपाल विद्युत् प्राधिकरण'],
      },
      {
        id: 'style',
        label: 'शैलीगत/प्रयोगगत सुधार',
        status: 'partial',
        summary: 'केही diagnostics अनिवार्य त्रुटि होइनन्; शैली वा प्रयोगगत सुधारको रूपमा देखाइन्छन्।',
        examples: ['शैलीगत सुझावहरू सन्दर्भअनुसार अपनाउन वा छोड्न सकिन्छ'],
      },
    ],
  },
  {
    title: 'विराम चिह्न नियम',
    categoryCode: 'Punctuation',
    tooltip: 'Section 5: विराम/उद्धरण/निर्देशक/सङ्क्षेप/ऐजन चिह्न',
    summary:
      'नेपाली लेखनमा अल्पविराम, अर्धविराम, पूर्णविराम, प्रश्नवाचक, उद्गार, निर्देशक/सापेक्षविराम (: / - / :-), उद्धरण, कोष्ठक, योजक, तिर्यक् विराम, सङ्क्षेप (.) र ऐजन (,,/…) को सन्दर्भअनुसार प्रयोग गर्नुपर्छ।',
    examples: [
      { wrong: 'नेपाल सुन्दर छ.', correct: 'नेपाल सुन्दर छ।' },
      { wrong: '"उनले भने"', correct: '\u201cउनले भने\u201d' },
      { wrong: 'अ. दु. अ .आ.', correct: 'अ. दु. अ. आ.' },
      { wrong: ', ,', correct: ',,' },
      { wrong: '...', correct: '\u2026' },
    ],
    subRules: [
      'अल्पविराम (,)',
      'अर्धविराम (;)',
      'पूर्णविराम (।)',
      'प्रश्नचिह्न (?)',
      'विस्मयचिह्न (!)',
      'निर्देशक/सापेक्षविराम (: / - / :-)',
      'उद्धरण (\' \' / “ ”) र कोष्ठक ( )',
      'योजक (-) र तिर्यक् विराम (/)',
      'सङ्क्षेप (.) र ऐजन (,, / …)',
    ],
  },
];

/**
 * Lookup: categoryCode → tooltip string.
 * Used by checker.js and deriver.js for hover tooltips on rule citations.
 */
export const RULE_TOOLTIPS = Object.fromEntries(
  RULES_SECTIONS.map((s) => [s.categoryCode, s.tooltip])
);

/** Keyword map shared by tooltip and category lookups. */
const RULE_KEYWORDS = {
  HrasvaDirgha: ['ह्रस्व', 'दीर्घ', 'hrasva', 'dirgha'],
  Chandrabindu: ['चन्द्रबिन्दु', 'शिरबिन्दु', 'अनुस्वार', 'पञ्चम'],
  ShaShaS: ['श/ष/स', 'ऊष्म', 'ष'],
  BaVa: ['ब/व', '3(ग)-बव'],
  RiKri: ['ऋ/कृ', 'ऋकार', 'रि/ऋ'],
  Halanta: ['हलन्त', 'halanta'],
  AadhiVriddhi: ['आदिवृद्धि', 'वृद्धि', 'अत्यधिक'],
  KshaChhya: ['क्ष/छ', 'क्ष', 'छ्य', 'ज्ञ', 'ग्याँ', 'ग्या'],
  GyaGyan: ['ज्ञ', 'ग्याँ', 'ग्या', 'ज्ञान', 'प्रज्ञा'],
  YaE: ['य/ए'],
  Sandhi: ['सन्धि', 'sandhi'],
  ShuddhaTable: ['शुद्ध', 'अशुद्ध', 'तालिका', 'पदयोग', 'पदवियोग', 'section4-phrase-style', 'तिर्यक्', 'शैक्षणिक व्याकरण'],
  Punctuation: ['विराम', 'चिह्न', 'punctuation', 'निर्देशक', 'सापेक्षविराम', 'सङ्क्षेप', 'ऐजन', ':-'],
};

const TARGET_MATCHERS = {
  HrasvaDirgha: [
    { test: /3\(क\)-PS-Saisanik-\(छ\)/, targetId: 'saishanik-abbreviations' },
    { test: /PS-Saisanik-ह्रस्वदीर्घ-\(च\)-अपवाद/, targetId: 'ka-uu' },
    { test: /PS-Saisanik-ह्रस्वदीर्घ-\(थ\)/, targetId: 'ka-uu' },
    { test: /PS-Saisanik-ह्रस्वदीर्घ-\((?:ब|भ)\)/, targetId: 'saishanik-final-i-verbs' },
    { test: /3\(क\)\(अ\)-/, targetId: 'ka-a' },
    { test: /3\(क\)\(आ\)-/, targetId: 'ka-aa' },
    { test: /3\(क\)\(इ\)-/, targetId: 'ka-i' },
    { test: /3\(क\)\(ई\)-/, targetId: 'ka-ii' },
    { test: /3\(क\)\(उ\)-/, targetId: 'ka-u' },
    { test: /3\(क\)\(ऊ\)-/, targetId: 'ka-uu' },
  ],
  Chandrabindu: [
    { test: /3\(ख\)-पञ्चम/, targetId: 'kha-a' },
    { test: /3\(ख\)\(अ\)-/, targetId: 'kha-a' },
    { test: /3\(ख\)\(आ\)-/, targetId: 'kha-aa' },
  ],
  Halanta: [
    { test: /ra-ya-ZWJ/, targetId: 'ra-ya-zwj' },
    { test: /विभक्ति-ZWNJ/, targetId: 'nga-vibhakti-zwnj' },
    { test: /हलन्त/, targetId: 'nga-halanta' },
    { test: /अजन्त/, targetId: 'nga-ajanta' },
    { test: /3\(ङ\)/, targetId: 'nga-halanta' },
  ],
  ShuddhaTable: [
    { test: /(?:PS-Saisanik-7\(क\)|शैक्षणिक व्याकरण ७\(क\)).*तिर्यक्/, targetId: 'tiryak-ka' },
    { test: /(?:PS-Saisanik-7\(ख\)|शैक्षणिक व्याकरण ७\(ख\)).*तिर्यक्/, targetId: 'tiryak-kha' },
    { test: /(?:PS-Saisanik-7\(ग\)|शैक्षणिक व्याकरण ७\(ग\)).*तिर्यक्/, targetId: 'tiryak-ga' },
    { test: /शैक्षणिक व्याकरण पदयोग \(ङ\).*स्वरूप/, targetId: 'saishanik-padayog-nga-swarup' },
    { test: /शैक्षणिक व्याकरण पदयोग \(घ\)/, targetId: 'saishanik-padayog-gha-bound' },
    { test: /शैक्षणिक व्याकरण पदयोग \(ञ\).*मध्यवर्ती नाम/, targetId: 'saishanik-padayog-nya-middle-name' },
    { test: /शैक्षणिक व्याकरण पदयोग \(ट\).*एकार्थी/, targetId: 'saishanik-padayog-ta-ekarthi' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(क\).*विभक्तिपछि आउने नामयोगी/, targetId: 'saishanik-padabiyog-ka-vibhakti-namayogi' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(ख\).*संस्थागत\/विषयगत/, targetId: 'saishanik-padabiyog-kha-institution' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(ग\).*सार्थक द्वित्व/, targetId: 'saishanik-padabiyog-ga-dwitva' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(घ\).*नामिक क्रिया/, targetId: 'saishanik-padabiyog-gha-namik-kriya' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(ङ\).*रीति जनाउने इकारान्त क्रिया/, targetId: 'saishanik-padabiyog-nga-gari' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(च\).*निपातहरू/, targetId: 'saishanik-padabiyog-ca-nipat' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(छ\).*जना शब्द अलग डिकामा/, targetId: 'saishanik-padabiyog-cha-jana' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(ज\).*विभाजक 'न'/, targetId: 'saishanik-padabiyog-ja-divisive-na' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(ञ\).*शीर्ष नाम/, targetId: 'saishanik-padabiyog-nya-title' },
    { test: /शैक्षणिक व्याकरण पदवियोग \(ट\).*दुईभन्दा बढी शब्दबाट बनेका समस्त शब्द/, targetId: 'saishanik-padabiyog-ta-multiword-samasa' },
    { test: /पदयोग/, targetId: 'padayog' },
    { test: /पदवियोग/, targetId: 'padabiyog' },
    { test: /section4-phrase-style/, targetId: 'style' },
  ],
};

/**
 * Resolve a rule citation string to its categoryCode.
 */
export function getCategoryForRule(ruleText) {
  if (!ruleText) return null;

  for (const section of RULES_SECTIONS) {
    if (ruleText.includes(section.title)) {
      return section.categoryCode;
    }
  }

  for (const [code, kws] of Object.entries(RULE_KEYWORDS)) {
    if (kws.some((kw) => ruleText.toLowerCase().includes(kw.toLowerCase()))) {
      return code;
    }
  }

  return null;
}

/**
 * Lookup: parse a rule citation string and return matching tooltip.
 */
export function getTooltipForRule(ruleText) {
  const cat = getCategoryForRule(ruleText);
  return cat ? (RULE_TOOLTIPS[cat] || null) : null;
}

export function getReferenceTargetForRule(ruleText, categoryCode) {
  const cat = categoryCode || getCategoryForRule(ruleText);
  if (!cat || !ruleText) return null;

  const matchers = TARGET_MATCHERS[cat] || [];
  for (const { test, targetId } of matchers) {
    if (test.test(ruleText)) {
      return { categoryCode: cat, targetId };
    }
  }

  return { categoryCode: cat, targetId: null };
}

/**
 * Resolve the best available reference summary for a rule citation.
 * Prefers a matched subsection summary, then falls back to the category summary.
 */
export function getRuleSummary(ruleText, categoryCode, fallbackText = ruleText, explanationText = '') {
  const cat = categoryCode || getCategoryForRule(ruleText);
  if (!cat) return null;

  const section = RULES_SECTIONS.find((item) => item.categoryCode === cat);
  if (!section) return null;

  const citedTarget = getReferenceTargetForRule(ruleText, cat);
  const explanationTarget = !citedTarget?.targetId && explanationText
    ? getReferenceTargetForRule(explanationText, cat)
    : null;
  const target = citedTarget?.targetId
    ? citedTarget
    : explanationTarget?.targetId
      ? explanationTarget
      : getReferenceTargetForRule(fallbackText, cat);
  if (target?.targetId && Array.isArray(section.referenceTargets)) {
    const referenceTarget = section.referenceTargets.find((item) => item.id === target.targetId);
    if (referenceTarget?.summary) {
      return referenceTarget.summary;
    }
  }

  return section.summary || null;
}

/**
 * Wrap a rule citation in a tooltip-enabled span.
 * Shared by checker.js and inspector.js.
 */
export function wrapRuleTooltip(ruleText, categoryCode, context = {}) {
  const citation = context.ruleCode || ruleText;
  const cat = categoryCode || getCategoryForRule(citation) || getCategoryForRule(ruleText);
  const tooltip = (cat && RULE_TOOLTIPS[cat]) || getTooltipForRule(citation);
  const citedTarget = getReferenceTargetForRule(citation, cat);
  const explanationTarget = !citedTarget?.targetId && context.explanation
    ? getReferenceTargetForRule(context.explanation, cat)
    : null;
  const target = citedTarget?.targetId
    ? citedTarget
    : explanationTarget?.targetId
      ? explanationTarget
      : getReferenceTargetForRule(ruleText, cat);
  const targetAttr = target?.targetId
    ? ` data-target="${escapeHtml(target.targetId)}"`
    : "";
  const contextAttr = Object.entries({
    word: context.word,
    incorrect: context.incorrect,
    correction: context.correction,
    explanation: context.explanation,
    rule: context.ruleCode ? `${ruleText} (${context.ruleCode})` : ruleText,
  })
    .filter(([, value]) => value)
    .map(([key, value]) => ` data-${key}="${escapeHtml(String(value))}"`)
    .join("");
  if (tooltip && cat) {
    return `<span class="rule-ref" tabindex="0" role="button" aria-label="${escapeHtml(tooltip)}" data-tooltip="${escapeHtml(tooltip)}" data-category="${escapeHtml(cat)}"${targetAttr}${contextAttr}>${escapeHtml(ruleText)}</span>`;
  }
  if (tooltip) {
    return `<span class="rule-ref" tabindex="0" role="button" aria-label="${escapeHtml(tooltip)}" data-tooltip="${escapeHtml(tooltip)}"${contextAttr}>${escapeHtml(ruleText)}</span>`;
  }
  return escapeHtml(ruleText);
}
